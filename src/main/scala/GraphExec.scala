package morkl

import scala.collection.mutable.Stack

/** the frame slots of a call's arguments in the callee: paths to its path parameters and spaces to its
 *  space parameters, each in order — a routine closed over its body's free names (Plan.closed) has more
 *  of either, which stay unbound */
private def argumentSlots(code: RecursiveOpGraph, args: Seq[Any | Null]): Seq[Int] =
  val paths = code.nodes.count(_.left.exists(_.operation == "ExtractPathRef"))
  var p = 0
  var s = paths
  args.map {
    case _: ITrie => s += 1; s - 1
    case _ => p += 1; p - 1
  }

/** Trie-native executor for the RecursiveOpGraph — the `exec` analog that operates directly on
 *  interned [[ITrie]]s and interned int-paths, with NO intermediate `eval` calls and NO old
 *  `PathValue` allocations (the current `exec` rebuilds `Space.Literal`s and calls `eval` per
 *  node).  Stack slots hold either an `ITrie` (space) or a `List[Int]` (an interned path). */
def execT(rog: RecursiveOpGraph, stack: Stack[Array[Any | Null]],
          index: PartialFunction[String, RecursiveOpGraph] = PartialFunction.empty): Unit =
  val l = rog.level
  var c = 0
  val s = stack.top
  inline def pos = (l, c)
  extension (p: (Int, Int)) inline def sget: ITrie = stack(stack.length - 1 - p._1)(p._2).asInstanceOf[ITrie]
  extension (p: (Int, Int)) inline def pget: List[Int] = stack(stack.length - 1 - p._1)(p._2).asInstanceOf[List[Int]]
  while c < rog.nodes.length do
    effort(EffortEvent.GraphNodeDispatch)                 // one executed operation-graph slot
    rog.nodes(c) match
      case Left(Node(op, constant, kind, inputs)) => kind match
        case "path" => s(c) = (op match
          case "ExtractPathRef" => pos.pget
          case "Constant" => internConstStr(constant)
          case "Concat" => inputs(0).pget ++ inputs(1).pget)
        // one entry into the ITrie algebra per space slot.  The descent INSIDE the ITrie/Patricia
        // operation is NOT counted (IntTrie.scala / IntTrieOps.scala carry no hooks) — see the
        // "WHAT IS NOT COUNTED" note in SpatialEvents.scala.
        case "space" => effort(EffortEvent.TrieOpEntry); s(c) = (op match
          case "Empty" => ITrie.empty
          // a self-call marked by Plan's stationary-argument rule (`r#s`) is ∅ when its arguments equal
          // the routine's own parameters, in its outermost frame
          case "Call" if constant.endsWith(Plan.Stationary) && {
              val params = stack(stack.length - 1)
              val args = inputs.map(a => stack(stack.length - 1 - a._1)(a._2))
              args.zip(argumentSlots(index(constant.stripSuffix(Plan.Stationary)), args)).forall {
                case (a: ITrie, k) => params(k) match
                  case b: ITrie => ITrie.equalT(a, b)
                  case _ => false
                case (a, k) => a == params(k)
              }
            } => ITrie.empty
          case "Call" =>
            effort(EffortEvent.CallEntry)
            effort(EffortEvent.GraphFrameAllocation)
            val code = index(constant.stripSuffix(Plan.Stationary))
            val cstack = Stack(new Array[Any | Null](code.nodes.length))
            val args = inputs.map(a => stack(stack.length - 1 - a._1)(a._2))
            for (arg, k) <- args.zip(argumentSlots(code, args)) do cstack.top(k) = arg
            execT(code, cstack, index)
            cstack.top.last.asInstanceOf[ITrie]
          case "ExtractSpaceMention" => pos.sget
          case "Singleton" => ITrie.singleton(inputs(0).pget)
          case "Literal" => iLiteralStr(constant)
          case "Union" => ITrie.union(inputs(0).sget, inputs(1).sget)
          case "Intersection" => val a = inputs(0).sget; if a.isEmpty then ITrie.empty else ITrie.intersection(a, inputs(1).sget)
          case "Subtraction" => val a = inputs(0).sget; if a.isEmpty then ITrie.empty else ITrie.subtraction(a, inputs(1).sget)
          case "Restriction" => val a = inputs(0).sget; if a.isEmpty then ITrie.empty else ITrie.restriction(a, inputs(1).sget)
          case "Raffination" => val a = inputs(0).sget; if a.isEmpty then ITrie.empty else ITrie.raffination(a, inputs(1).sget)
          case "Composition" => val a = inputs(0).sget; if a.isEmpty then ITrie.empty else ITrie.composition(a, inputs(1).sget)
          case "Wrap" => val a = inputs(0).sget; if a.isEmpty then ITrie.empty else ITrie.wrap(inputs(1).pget, a)
          case "Unwrap" => val a = inputs(0).sget; if a.isEmpty then ITrie.empty else ITrie.unwrap(a, inputs(1).pget)
          case "TailsUnion" => ITrie.tailsUnion(inputs(0).sget)
          case "TailsIntersection" => ITrie.tailsIntersection(inputs(0).sget)
          case "Range" => val Array(lo, hi) = constant.split(",", 2).map(_.toInt); ITrie.range(inputs(0).sget, lo, hi)  // native ordered trie-slice
          case "FoldStep" => inputs(0).sget                // a Fold body's value; its update is read by the Fold
          case "Iteration" => throw IllegalStateException("Iteration should be a recursive subgraph")
          case other => throw IllegalStateException(s"execT: unsupported flat op $other"))
      case Right(sg: RecursiveOpGraph) =>
        sg.root.operation match
          case "Iteration" =>
            // each child of the source trie IS a (head, tail-trie) group — no regrouping.  Reuse ONE
            // body frame across children: execT overwrites every slot it reads, so no per-child
            // Array allocation / Stack churn is needed (hot in deep nested iterations, e.g. n-queens).
            val src = sg.root.inputs(0).sget
            effort(EffortEvent.GraphFrameAllocation)       // ONE frame, reused across every child
            val frame = new Array[Any | Null](sg.nodes.length)
            val last = sg.nodes.length - 1
            stack.push(frame)
            var acc = ITrie.empty
            src.children.foreach { case (k, sub) =>
              effort(EffortEvent.LoopBodyEntry)
              frame(0) = k :: Nil; frame(1) = sub
              execT(sg, stack, index)
              acc = ITrie.union(acc, frame(last).asInstanceOf[ITrie])
            }
            stack.pop()
            s(c) = acc
          case "Fixpoint" =>
            // lowered union-saturating recursion `r(m) = m ∪ r(next(m))`: faithfully match eval,
            // which unions `m` over every iterate m_0, next(m_0), next²(m_0), … and stops when the
            // argument stabilises (next(m)==m).  Accumulating the union (rather than returning the
            // final iterate) is correct for ANY `next`, not only extensive (monotone-growing) ones.
            effort(EffortEvent.GraphFrameAllocation)
            val frame = new Array[Any | Null](sg.nodes.length)
            val last = sg.nodes.length - 1
            stack.push(frame)
            var cur = sg.root.inputs(0).sget
            var done = false
            while !done do
              effort(EffortEvent.FixpointRound)            // counts the terminating round too
              frame(0) = cur
              execT(sg, stack, index)
              // `X |-> X u F(X)`, not `F` — MORKL.scala's `eval` Fixpoint arm and
              // terminating/fixpoint_is_lfp.smt2 (O1) carry the argument.
              val nxt = ITrie.union(cur, frame(last).asInstanceOf[ITrie])
              if ITrie.equalT(nxt, cur) then done = true else cur = nxt
            stack.pop()
            s(c) = cur
          case "DeltaFixpoint" =>
            // Plan's semi-naive schedule for a step that distributes over unions (Plan.additive): the
            // first round applies the step to the initial value (an additive step may add to ∅), each
            // later one to the last round's new paths only; a round that adds nothing ends it
            effort(EffortEvent.GraphFrameAllocation)
            val frame = new Array[Any | Null](sg.nodes.length)
            val last = sg.nodes.length - 1
            stack.push(frame)
            var cur = sg.root.inputs(0).sget
            var delta = cur
            var more = true
            while more do
              effort(EffortEvent.FixpointRound)
              frame(0) = delta
              execT(sg, stack, index)
              delta = ITrie.subtraction(frame(last).asInstanceOf[ITrie], cur)
              more = !delta.isEmpty
              cur = ITrie.union(cur, delta)
            stack.pop()
            s(c) = cur
          case "Fold" =>
            // the groups in canonical order (by the items' own order, not their interned ids), the
            // accumulator path threaded through: slots (head, accumulator, rest); the body's last node
            // (`FoldStep`) is its value, and the Singleton it reads second is the next accumulator
            val src = sg.root.inputs(0).sget
            var acc = sg.root.inputs(1).pget
            effort(EffortEvent.GraphFrameAllocation)
            val frame = new Array[Any | Null](sg.nodes.length)
            val Left(Node(_, _, _, Vector(_, stepC))) = sg.nodes.last: @unchecked
            val Left(Node(_, _, _, Vector(updC))) = sg.lookup(stepC): @unchecked
            stack.push(frame)
            var out = ITrie.empty
            src.children.toVector.sortBy((k, _) => Interner.unintern(k)).foreach { case (k, sub) =>
              effort(EffortEvent.LoopBodyEntry)
              frame(0) = k :: Nil; frame(1) = acc; frame(2) = sub
              execT(sg, stack, index)
              out = ITrie.union(out, frame(sg.nodes.length - 1).asInstanceOf[ITrie])
              acc = stack(stack.length - 1 - updC._1)(updC._2).asInstanceOf[List[Int]]
            }
            stack.pop()
            s(c) = out
          case other => throw IllegalStateException(s"execT: unsupported subgraph root $other")
    c += 1
  end while

/** Run a transpiled routine graph through [[execT]], binding inputs by NAME (robust to the
 *  optimizer reordering nodes): each top-level ExtractPathRef/ExtractSpaceMention slot is filled
 *  from `refs`/`mentions`.  `index` resolves any Call'd routines.  Returns the result [[ITrie]]. */
def runGraphT(g: RecursiveOpGraph, refs: Map[String, List[Int]] = Map.empty, mentions: Map[String, ITrie] = Map.empty,
              index: PartialFunction[String, RecursiveOpGraph] = PartialFunction.empty): ITrie =
  effort(EffortEvent.GraphFrameAllocation)                 // the top-level frame
  val frame = new Array[Any | Null](g.nodes.length)
  for (nl, i) <- g.nodes.iterator.zipWithIndex do nl match
    case Left(Node("ExtractPathRef", name, _, _)) => refs.get(name).foreach(frame(i) = _)
    case Left(Node("ExtractSpaceMention", name, _, _)) => mentions.get(name).foreach(frame(i) = _)
    case _ => ()
  val stack = Stack(frame)
  execT(g, stack, index)
  stack.top.last.asInstanceOf[ITrie]

/** Same, but through the original eval-based [[exec]] (SpaceValue stack), for comparison. */
def runGraph(g: RecursiveOpGraph, refs: Map[String, PathValue] = Map.empty, mentions: Map[String, SpaceValue] = Map.empty,
             index: PartialFunction[String, RecursiveOpGraph] = PartialFunction.empty): SpaceValue =
  val frame = new Array[PathValue | SpaceValue | Null](g.nodes.length)
  for (nl, i) <- g.nodes.iterator.zipWithIndex do nl match
    case Left(Node("ExtractPathRef", name, _, _)) => refs.get(name).foreach(frame(i) = _)
    case Left(Node("ExtractSpaceMention", name, _, _)) => mentions.get(name).foreach(frame(i) = _)
    case _ => ()
  val stack = Stack(frame)
  exec(g, stack, index)
  stack.top.last.asInstanceOf[SpaceValue]
