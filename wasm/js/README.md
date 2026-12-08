# @ricemath/steam

IAPWS-IF97 steam properties for Node 22 and browsers. The package holds the WebAssembly module
`steam.wasm` of [ricemath-steam](https://github.com/ricemath/ricemath-steam-rust) and the wrapper
`steam.js` with no dependency. All numbers come from the module; the wrapper computes nothing.

```sh
npm install @ricemath/steam
```

```js
import {load, SteamError} from '@ricemath/steam';

const steam = await load(); // reads the packaged steam.wasm
console.log(steam.version);
const state = steam.f64.region1(3, 300); // p in MPa, t in K
console.log(state.h, state.s);
try {
  steam.f64.region1(-1, 300);
} catch (e) {
  if (e instanceof SteamError) console.log(e.code, e.input);
}
```

`load(bytes)` with an `ArrayBuffer`, a typed-array view or a compiled `WebAssembly.Module` still
works. The members, results and errors are in
[docs/wasm.md](https://github.com/ricemath/ricemath-steam-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
