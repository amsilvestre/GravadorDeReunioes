# Runtime DLLs

This directory holds runtime DLLs that are bundled with the application installer.

## vulkan-1.dll

**Source:** Vulkan SDK runtime directory — `%VULKAN_SDK%\Runtime\vulkan-1.dll`

Alternatively, download from [LunarG Vulkan SDK](https://vulkan.lunarg.com/sdk/home).

**Instructions:**
1. Place `vulkan-1.dll` in this `libs/` directory before building the installer
2. The DLL is redistributable under the Vulkan SDK license terms
3. The Inno Setup installer will bundle this DLL alongside the executable

**Note:** The app gracefully handles a missing `vulkan-1.dll` at runtime — the GPU detection module returns `vulkan_available: false` and falls back to CPU-only inference. However, for release builds, the DLL SHOULD be present to enable GPU acceleration.