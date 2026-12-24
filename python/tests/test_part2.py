# Copyright (c) 2026 Kevin J. Rice
"""Part 2: Rust bit parity, array outputs, region codes and per-call error details."""

import ctypes
import inspect

import pyrmathsteam as steam
import pytest
from pyrmathsteam import _errors, _native
from test_part1 import _bits

# Bit patterns from one run of the Rust core through the C exports, not oracle fixtures.
# Each line gives function/inputs, then f64 and f32 result bits separated by colons.
# Hex encodes struct.pack("<d", v) as a u64; f32 uses struct.pack("<f", v) as a u32.
# States: p t rho v u h s cp cv w; coefficients: alpha kappa mu; wet: v u h s.
BITS = """
region5,0.5,1500:3fe000000000000040977000000000003fe71cb852362e043ff6271ed7dea01040b1af7e3bebb41240b463c4bfc5a11c40234ee4b898522f4004edc2edd77ae840013a1e289147ad408ca88cad804134:3f00000044bb80003f38e5c33fb138f7458d7bf245a31e26411a772640276e174009d0f144654465
region5,30,2000:403e000000000000409f40000000000040400ea9fa160a2c3f9fe2c6d44ec9c440b605120496c5c040b9ab39ddaab9ff402112a3b4da4856400715e9432627da40032acaa9d7fd154090ad7a58a5066c:41f0000044fa0000420075503cff163745b0289045cd59cf4108951e4038af4a4019565544856bd3
region5_thermal_coefficients,0.5,1500:3f45dfb91627cb19400000143b0adaf13fe6291519c254e8:3a2efdc9400000a23f3148a9
region5_thermal_coefficients,30,2000:3f40ac617b53d9213fa0dacf684476463fc864cf1f7d7dba:3a05630c3d06d67b3e432679
region5_ph,1,5000:3ff000000000000040961e8b77927be03ff87e83137386443fe4e725a662b20140b0fac8a77073c540b388000000000040225dea78d6dbad40048f89d852561a4000d8797dcbe14c408be67a5db9934c:3f80000044b0f45c3fc3f4193f27392d4587d645459c40004112ef5440247c4f4006c3cc445f33d3
region5_ph,30,6000:403e000000000000409c1fe73c22db3f4041e344cff9c7193f9c9f770c7099f140b429702c3f8d2340b770000000000040207898312087b2400699769493236a400296726109de90408fb6d8563e046c:41f0000044e0ff3a420f1a263ce4fbb845a14b8145bb80004103c4c24034cbb54014b393447db6c3
region5_ps,1,9:3ff0000000000000409494134d8181783ffa55e6774960243fe370ffc9bc25fb40b02de7a85ff99d40b28d72e1c031404022000000000000400415bc977d714c40005d2cfd1d55da408afa9a279945f5:3f80000044a4a09a3fd2af343f1b87fe45816f3d45946b97411000004020ade54002e9684457d4d1
region5_ps,30,8:403e0000000000004099db40a723ded1404385c59153a2313f9a39e0e18c5b1240b2d8fc3c0e65a840b5d953e45e41a44020000000000000400638d1a4dd66d440021bbee75e5e2a408e73699f06ec56:41f0000044ceda05421c2e2d3cd1cf074596c7e245aeca9f410000004031c68d4010ddf744739b4d
region_of,3,300:3ff0000000000000:3f800000
region_of,30,1500:4014000000000000:40a00000
state_pt,3,300:40080000000000004072c00000000000408f2ed2d242236c3f506b542c2716d9405c14c9d15cdded405cd53393c248003fd91b5b9df0aa114010b12a1b2185ce40107c1c45ee85f340978ef4f361257f:4040000043960000447976973a835aa142e0a64f42e6a99d3ec8dadd408589514083e0e244bc77a8
state_pt,30,1500:403e00000000000040977000000000004045aadb786da9a53f97a144ddc44d1740b17af38492ff7140b42f3c32241274401eeb36d30f360f4005d164de49213640018abf9e0d3404408d04624ec31732:41f0000044bb8000422d56dc3cbd0a27458bd79c45a179e240f759b7402e8b27400c55fd44682312
saturated_liquid,300:3f6cf8c3fbc8dfb64072c00000000000408f241d35e2123b3f5070f9b29a5665405c249280d8bf4c405c24cca643b2883fd928efe4e77cde4010b9b9ddbf97ff40108626e7e54dde40977be644aec9f7:3b67c62043960000447920ea3a8387ce42e1249442e126653ec9477f4085cdcf4084313744bbdf32
saturated_liquid,600:4028b04a001b53ca4082c0000000000040844b49106275bd3f593aa1910d9fff409738d52a051ade409784dddae9adc9400c2670867675c2401bd30c6fc04aca40085cdb4d73235a40877d2f491f917d:414582504416000044225a493ac9d50d44b9c6a944bc26ef4061338440de98634042e6da443be97a
saturated_vapor,300:3f6cf8c3fbc8dfb64072c000000000003f9a33872a29863140438a80e31c7fdc40a2d75a045f103e40a3ebc93862860c402108fa91815bb83ffe9f77deb1ad3e3ff712d716345805407abe68b6ea237f:3b67c620439600003cd19c39421c54074516bad0451f5e4a410847d53ff4fbbf3fb896b943d5f346
saturated_vapor,600:4028b04a001b53ca4082c00000000000405234024ee590f53f8c20820970e8bf40a398e9ec06915f40a4ebfc01dc51c64015e4c18b412cf64022569ebe35c38f400aa54c0d4c416d407c91adcec6358c:41458250441600004291a0123c610410451cc74f45275fe040af260c4112b4f640552a6043e48d6e
state_ph,3,500:400800000000000040787cabff25e8bd408d8cb65a9344fc3f5153a6ef476518407f0d3ceceefcd3407f3ffffffffffd3ff82b79676533f74010f2af58f45fea400d5ec94bf3d0594097e53825c1e358:4040000043c3e560446c65b33a8a9d3743f869e743fa00003fc15bcb4087957b406af64a44bf29c1
state_ph,1,3000:3ff0000000000000408128f955b6946c401043167de01d8f3fcf7bfc8c47abfb40a5840eb5f0202040a7700000000000401c2155f646e6154001520929a16cca3ff9d9a88d47c1e84081aa14ab13df41:3f800000440947cb408218b43e7bdfe4452c2076453b800040e10ab0400a90493fcecd44440d50a5
state_ps,3,1:40080000000000004075b023ae52e23f408e8682c3b12fef3f50c5dcb4b34f894073483f35a8399340737962e2419ee63feffffffffffff34010bcd8497e83cd400f2c09e0a1cc2540986c6d1ecee521:4040000043ad811d447434163a862ee6439a41fa439bcb173f8000004085e6c24079604f44c36369
state_ps,1,7:3ff00000000000004080e7965271a46440108a3569c7c3d23fcef49af0bac1df40a568d5b041d95240a74c83a5333f67401c00000000000040016a664a8d4b6b3ff9ed4894a7d5ea408184c05c50f5b5:3f80000044073cb3408451ab3e77a4d8452b46ae453a641d40e00000400b53323fcf6a45440c2603
thermal_coefficients_pt,3,300:3f322d3ca684d9c33f3d410c9e73ccf5bfcc2e7c26c3c443:399169e539ea0865be6173e1
thermal_coefficients_pt,1,700:3f587330c01fa8f33ff02f254629412e401aaecd47526096:3ac399863f81792a40d5766a
quality_ph,1,1500:3fd76cd0a7111254:3ebb6685
quality_ph,10,2000:3fdcc2fab5a60697:3ee617d6
quality_ps,1,4:3fdacb3da0e9ba36:3ed659ed
quality_ps,10,4:3fd226a861384aa9:3e913543
wet_properties_px,1,0:3f5277f6049299a04087cc71e3f70b374087d576771746cc40011b81e566d2a7:3a93bfb0443e638f443eabb44008dc0f
wet_properties_px,10,1:3f927764bec7f00b40a3e2460c8c3e0240a54af1f43a6f0a401676abd5c551f9:3c93bb26451f1230452a579040b3b55f
surface_tension,300:3fb25a02e0a2ee0b:3d92d017
surface_tension,647.096:0000000000000000:00000000
viscosity,0,300:3ee47c6084c34d99:3723e304
viscosity,1000,300:3f4bf495d802e9d2:3a5fa4af
"""


def _rows() -> list[tuple[str, tuple[float, ...], str]]:
    """Pair each input header with its Rust result bits."""
    rows = []
    for line in BITS.strip().splitlines():
        header, double, single = line.split(":")
        name, *args = header.split(",")
        for suffix, bits in (("", double), ("_f32", single)):
            rows.append((name + suffix, tuple(map(float, args)), bits))
    return rows


@pytest.mark.parametrize(("name", "args", "bits"), _rows())
def test_bits_of_rust_core(name: str, args: tuple[float, ...], bits: str) -> None:
    """Given valid inputs, when either precision runs, then every result bit matches Rust."""
    assert name in steam.__all__
    result = getattr(steam, name)(*args)
    values = result if isinstance(result, tuple) else (result,)
    actual = "".join(_bits(v, single=name.endswith("_f32")) for v in values)
    assert actual == bits
    assert result == getattr(steam, name)(
        **dict(zip(inspect.signature(getattr(steam, name)).parameters, args, strict=True))
    )


@pytest.mark.parametrize(
    ("name", "args", "expected"),
    [
        ("region5", (1.0, 300.0), (steam.OutOfRangeError, 514, "t", 1)),
        ("state_pt", (-1.0, 300.0), (steam.InvalidInputError, 257, "p", 0)),
        ("surface_tension", (700.0,), (steam.OutOfRangeError, 258, "t", 0)),
        ("viscosity", (-1.0, 300.0), (steam.InvalidInputError, 257, "rho", 0)),
        ("wet_properties_px", (1.0, 2.0), (steam.OutOfRangeError, 514, "x", 1)),
        ("region5_ph", (1.0, float("nan")), (steam.InvalidInputError, 513, "h", 1)),
        ("thermal_coefficients_pt", (1.0, float("inf")), (steam.InvalidInputError, 513, "t", 1)),
        ("region5_thermal_coefficients", (-1.0, 1500.0), (steam.InvalidInputError, 257, "p", 0)),
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_details(
    name: str,
    args: tuple[float, ...],
    expected: tuple[type[steam.SteamError], int, str, int],
    suffix: str,
) -> None:
    """Given invalid inputs, when called, then class and details match that C call."""
    error, status, field, position = expected
    key = f"rm_steam_{name}{suffix}"
    detail = _native.Detail()
    out = _native.OUTPUTS[key]()
    code = getattr(_native.LIB, key)(*args, ctypes.byref(out), ctypes.byref(detail))
    with pytest.raises(error) as caught:
        getattr(steam, name + suffix)(*args)
    assert code == status == detail.code == caught.value.status
    assert caught.value.name == field == detail.field.decode()
    assert caught.value.position == position
    assert caught.value.reason == detail.reason.decode()
    assert caught.value.reason
    # A success and another error cannot mutate the earlier exception's details.
    steam.viscosity(0.0, 300.0)
    with pytest.raises(steam.InvalidInputError):
        steam.region5(-1.0, 1500.0)
    assert caught.value.reason == detail.reason.decode()


@pytest.mark.parametrize(
    ("status", "error", "kind_name"),
    [
        (3, steam.NoValueError, "no_value"),
        (4, steam.NullPointerError, "null_pointer"),
        (5, steam.PanicError, "panic"),
        (6, steam.UnknownError, "unknown_error"),
        (7, steam.UnknownError, "invalid_std_dev"),
        (99, steam.UnknownError, "unknown"),
    ],
)
def test_other_status_codes_map_to_their_class(
    status: int, error: type[steam.SteamError], kind_name: str
) -> None:
    """Given a status code 3 to 7 or an unassigned one, when it is checked, then its class and C kind name are raised."""
    with pytest.raises(error) as caught:
        _errors.check(status, _native.Detail())
    assert isinstance(caught.value, steam.SteamError)
    assert caught.value.status == status
    assert caught.value.kind_name == kind_name
    assert isinstance(caught.value, ArithmeticError) == (status == 3)
    assert not isinstance(caught.value, ValueError)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_null_out_pointer_maps_to_null_pointer_error(suffix: str) -> None:
    """Given a NULL out pointer, when C runs region1, then code 4 maps to NullPointerError."""
    detail = _native.Detail()
    code = getattr(_native.LIB, f"rm_steam_region1{suffix}")(3.0, 300.0, None, ctypes.byref(detail))
    assert code == 4 + 3 * 256
    with pytest.raises(steam.NullPointerError) as caught:
        _errors.check(code, detail)
    assert caught.value.kind_name == "null_pointer"
    assert caught.value.name == "out"
    assert caught.value.position == 2


def test_region_and_array_types() -> None:
    """Given structured outputs, when called, then their Python types preserve the contract."""
    for suffix in ("", "_f32"):
        assert getattr(steam, "region_of" + suffix)(3.0, 300.0) is steam.Region.LIQUID
        assert isinstance(getattr(steam, "region5_thermal_coefficients" + suffix)(1, 1500), tuple)
        assert isinstance(getattr(steam, "wet_properties_px" + suffix)(1, 0.5), tuple)
