# DInput8 proxy host fixture

`dinput8_host.c` is the parent-owned controlled host. It calls
`DirectInput8Create` from ordinary application code, waits through the explicit
`AndromedaQueryStatus` ABI, then creates a WARP D3D11 swapchain and presents
120 frames. It does not call registration exports and does not claim Wine has
the native `GetdfDIJoystick` export.
