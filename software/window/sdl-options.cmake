# Parts of SDL that the window does not use, and that ask for more packages to build. Read by CMake before the sources of SDL.
foreach(part SDL_X11_XTEST SDL_X11_XSCRNSAVER SDL_JACK SDL_SNDIO SDL_CAMERA SDL_GPU SDL_RENDER_GPU SDL_VULKAN SDL_SHARED SDL_TESTS SDL_EXAMPLES)
  set(${part} OFF CACHE BOOL "" FORCE)
endforeach()
# From another computer, cargo-zigbuild gives the compiler in its own file.
foreach(target aarch64_unknown_linux_gnu x86_64_unknown_linux_gnu x86_64_pc_windows_gnu aarch64_pc_windows_gnullvm)
  if(DEFINED ENV{CMAKE_TOOLCHAIN_FILE_${target}})
    include($ENV{CMAKE_TOOLCHAIN_FILE_${target}})
  endif()
endforeach()
