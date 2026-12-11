cmake_minimum_required(VERSION 3.16)
project(rust_vs_cpp)

find_package(ZLIB)

set(CMAKE_VERBOSE_MAKEFILE "1")
set(CMAKE_EXPORT_COMPILE_COMMANDS "1")
set(CMAKE_CXX_STANDARD "20")
# set(CMAKE_CXX_COMPILER "clang++")

# Toggle AddressSanitizer on or off during configuration
option(ENABLE_ASAN "Enable AddressSanitizer" ON)

add_executable(weak_ptr_cpp weak_ptr.cpp)
target_compile_options(weak_ptr_cpp PRIVATE -Wall -Wextra -g)


add_executable(match_perf match_perf.cpp)
target_link_libraries(match_perf PRIVATE ZLIB::ZLIB)

if(ENABLE_ASAN)
    target_compile_options(weak_ptr_cpp PRIVATE -fsanitize=address -fno-omit-frame-pointer -O1)
    target_link_options(weak_ptr_cpp PRIVATE -fsanitize=address)
    target_compile_options(match_perf PRIVATE -fsanitize=address -fno-omit-frame-pointer -O1)
    target_link_options(match_perf PRIVATE -fsanitize=address)
endif()
