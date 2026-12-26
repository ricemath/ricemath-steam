# Methods of src/by_name.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## state_from

The state of a supported pair of inputs, in either order. Definition: the pair `(input1, input2)` is mapped to the pair function of the crate: (P, T) to `state_pt`, (P, H) to `state_ph`, (P, S) to `state_ps`, (P, Quality) to `state_px`, (T, Quality) to `state_tx`, (T, S) to `state_ts`, and the further pairs listed in the doc of `src/by_name.rs`. An unsupported pair gives `Error::InvalidInput`. The numbers come from the called function.

## property

One property of the state of `state_from`. Definition: it calls `state_from` and returns the field named by `output`, bit for bit, in the units of the module doc of `src/by_name.rs`.

## property_text

The same as `property` with names as text. Definition: `output`, `input1` and `input2` are names without case, full names or letters of common use; each is mapped to a `Property`, then `property` runs. An unknown name gives `Error::InvalidInput` with the list of valid names.
