# The C++ back-end's runtime: libzippy_fst, the store and native operations over OpenFst
# (zippy_fst.cc) plus the batch runner transpiled programs link against.
#
#   cmake -S cpp -B <build> -DOPENFST_SOURCE_DIR=<checkout of github.com/google-research/openfst>
#   cmake --build <build> -j
#
# OpenFst is built from source as a sub-project, with the Abseil it fetches itself; both are linked
# statically into the one shared library, so a transpiled program needs only `-lzippy_fst`.
# FstBackend.scala finds the build directory through $ZIPPY_FST.
cmake_minimum_required(VERSION 3.22)
project(zippy_fst LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)
if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release)
endif()

set(OPENFST_SOURCE_DIR "" CACHE PATH "a checkout of github.com/google-research/openfst")
if(NOT OPENFST_SOURCE_DIR OR NOT EXISTS "${OPENFST_SOURCE_DIR}/CMakeLists.txt")
  message(FATAL_ERROR "set -DOPENFST_SOURCE_DIR to a checkout of github.com/google-research/openfst")
endif()

set(OPENFST_BUILD_TESTS OFF CACHE BOOL "" FORCE)
set(OPENFST_ENABLE_BIN OFF CACHE BOOL "" FORCE)
set(OPENFST_ENABLE_INSTALL OFF CACHE BOOL "" FORCE)
add_subdirectory("${OPENFST_SOURCE_DIR}" openfst EXCLUDE_FROM_ALL)

add_library(zippy_fst SHARED zippy_fst.cc)
target_include_directories(zippy_fst PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}")
target_link_libraries(zippy_fst PRIVATE fst)
target_compile_options(zippy_fst PRIVATE -O2)
