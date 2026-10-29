# FFXIV events example

Consumes the optional `ffxiv.client_state` v1 service. Start subscribes and
stores its initial snapshot without counting it as Login. Callbacks copy
state/counters only; the normal frame callback renders them with frame tokens.
Stop closes the subscription, observes quiescence and releases its handle.

Copying in the callback is this example's design, not an API prohibition on
game/native calls. Other interfaces remain usable subject to their own thread,
scope and lifetime requirements. Render-owner delivery does not grant game-thread
affinity; UI drawing needs an active frame. You may copy and retain the complete
event value, but its borrowed packet pointer expires when the callback returns.

Login is a sampled game-framework observation, not authentication or world
readiness. Logout includes native Type/Code when valid. Events are delivered on
the host render owner, not the native hook thread. A late subscriber receives no
synthetic Login or history. FIFO retention is bounded; RESYNC replaces lost
pending transitions with the current baseline and reports cumulative loss.

Build offline with the installed Windows GNU C compiler:

```sh
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -static-libgcc \
  -Iandromeda-abi/include -Iandromeda-ffxiv-api/include \
  examples/plugins/ffxiv-events/plugin.c -o target/andromeda_ffxiv_events.dll
```

The runtime must be built with its optional `ffxiv` feature and select its
supported executable build. Copying/staging the DLL plus `plugin.json` is a
separate manual deployment action; the verification fixture never deploys it.
No dependency on Dalamud, game-object pointers or native bindings is required
by this plugin. The read-only probe export is used by controlled tests to
observe the actual example callbacks; it does not produce events.
