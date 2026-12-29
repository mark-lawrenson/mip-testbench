# For the targets highs-checked and candidate-checked of build.sh. HiGHS's check against a known solution is made of
# the assertions in one file, which a release build leaves out. This keeps those and no others.
cmake_language(DEFER CALL set_source_files_properties ${CMAKE_SOURCE_DIR}/highs/mip/HighsDebugSol.cpp
    DIRECTORY ${CMAKE_SOURCE_DIR}/highs PROPERTIES COMPILE_OPTIONS -UNDEBUG)
