# Platform status

| Platform | Status | Evidence / limitation |
|---|---|---|
| Windows | Exercised | The hello-world window opened; create, resize, redraw, focus, and close events were observed. |
| Linux | Unverified | No runtime test performed. |
| macOS | Unverified | No runtime test performed. |
| Android | Unverified | No runtime test performed. |
| iOS | Unverified | No runtime test performed. |
| WebAssembly | Unverified | No runtime test performed. |

Windowing currently uses `winit`. Compile and exercise each target before
claiming platform support. This table records verification, not upstream crate
capabilities.
