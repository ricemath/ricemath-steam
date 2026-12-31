//! Shared read-only snapshot used by the compatibility test and explicit generator.
use core::fmt::Write as _;
use ricemath_steam::{Error, Float, State};
use std::collections::BTreeMap;
use std::path::Path;

type Snapshot = BTreeMap<String, String>;

pub(crate) fn differences(pinned: &Snapshot, current: &Snapshot) -> Vec<String> {
    pinned
        .iter()
        .filter(|(key, value)| current.get(*key) != Some(*value))
        .map(|(key, _)| key.clone())
        .collect()
}

pub(crate) fn signatures() -> std::io::Result<Snapshot> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = Snapshot::new();
    for entry in std::fs::read_dir(root.join("src"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path)?;
        let module = path.file_stem().unwrap_or_default().to_string_lossy();
        let mut lines = source.lines();
        while let Some(line) = lines.next() {
            let line = line.trim();
            let public = line.starts_with("pub fn ") || line.starts_with("pub const fn ");
            let trait_method = module == "float" && line.starts_with("fn ") && line.ends_with(';');
            if public || trait_method {
                let mut signature = line.to_owned();
                while !signature.contains('{') && !signature.ends_with(';') {
                    let Some(next) = lines.next() else {
                        break;
                    };
                    signature.push(' ');
                    signature.push_str(next.trim());
                }
                let signature = signature
                    .split('{')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .trim_end_matches(';');
                let name = signature
                    .split("fn ")
                    .nth(1)
                    .unwrap_or_default()
                    .split(['<', '('])
                    .next()
                    .unwrap_or_default();
                out.insert(
                    format!("rust {module}::{name}"),
                    signature.split_whitespace().collect::<Vec<_>>().join(" "),
                );
            } else if line.starts_with("pub use ") {
                let mut export = line.to_owned();
                while !export.ends_with(';') {
                    let Some(next) = lines.next() else {
                        break;
                    };
                    export.push_str(next.trim());
                }
                let (origin, items) = export
                    .trim_start_matches("pub use ")
                    .trim_end_matches(';')
                    .split_once("::")
                    .unwrap_or(("", &export));
                for item in items
                    .trim_matches(['{', '}'])
                    .split(',')
                    .map(str::trim)
                    .filter(|item| !item.is_empty())
                {
                    out.insert(format!("export {item}"), origin.to_owned());
                }
            }
        }
    }
    c_signatures(root, &mut out)?;
    Ok(out)
}

fn c_signatures(root: &Path, out: &mut Snapshot) -> std::io::Result<()> {
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_steam.h"))?;
    for line in header
        .lines()
        .filter(|line| line.contains("rm_steam_") && line.ends_with(");"))
    {
        let before = line.split('(').next().unwrap_or_default();
        let name = before
            .split_whitespace()
            .last()
            .unwrap_or_default()
            .trim_start_matches('*');
        out.insert(
            format!("c {name}"),
            line.split_whitespace().collect::<Vec<_>>().join(" "),
        );
    }
    Ok(())
}

pub(crate) trait Bits: Float {
    fn bits(self) -> String;
}
impl Bits for f64 {
    fn bits(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    fn bits(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}
trait Output {
    fn encode(self) -> String;
}
impl<T: Bits> Output for T {
    fn encode(self) -> String {
        self.bits()
    }
}
impl<T: Bits> Output for State<T> {
    fn encode(self) -> String {
        [
            self.p, self.t, self.rho, self.v, self.u, self.h, self.s, self.cp, self.cv, self.w,
        ]
        .map(Bits::bits)
        .join(" ")
    }
}
impl<T: Bits, const N: usize> Output for [T; N] {
    fn encode(self) -> String {
        self.map(Bits::bits).join(" ")
    }
}
impl Output for ricemath_steam::Region {
    fn encode(self) -> String {
        format!("{self:?}")
    }
}
fn record_many<O: Output, const N: usize>(
    out: &mut Snapshot,
    name: &str,
    typ: &str,
    values: [Result<O, Error>; N],
) {
    let name = if name.contains("::") {
        name.to_owned()
    } else {
        format!("{name}::{name}")
    };
    for (index, value) in values.into_iter().enumerate() {
        let encoded = match value {
            Ok(value) => value.encode(),
            Err(error) => format!("Err: {error:?}"),
        };
        out.insert(format!("bits {name} {typ} {index}"), encoded);
    }
}

fn calls<T: Bits>(out: &mut Snapshot, typ: &str) {
    macro_rules! call {
        ($function:path; $(($($x:expr),+)),+ $(,)?) => {{
            record_many(out, stringify!($function), typ, [$($function($(T::from_f64($x)),+)),+]);
        }};
    }
    use ricemath_steam::{
        b23, conductivity, conductivity_critical, dielectric, refractive, region1, region2,
        region2_metastable, region3, region4, region5, select, surface, viscosity,
    };
    call!(region1; (3.0,300.0),(10.0,400.0),(20.0,500.0));
    call!(region2; (0.1,500.0),(1.0,700.0),(10.0,900.0));
    call!(region2_metastable; (1.0,450.0),(1.0,440.0),(1.5,450.0));
    call!(region3; (500.0,650.0),(200.0,650.0),(500.0,750.0));
    call!(region3::region3_pt; (25.0,650.0),(40.0,700.0),(70.0,750.0));
    call!(region3::saturated_liquid_region3; (630.0),(640.0),(645.0));
    call!(region3::saturated_vapor_region3; (630.0),(640.0),(645.0));
    call!(region5; (0.5,1500.0),(10.0,1800.0),(30.0,2000.0));
    call!(region5::region5_thermal_coefficients; (0.5,1500.0),(10.0,1800.0),(30.0,2000.0));
    call!(region5::region5_ph; (0.5,5000.0),(10.0,6000.0),(30.0,7000.0));
    call!(region5::region5_ps; (0.5,9.0),(10.0,8.0),(30.0,7.5));
    call!(region4::saturation_pressure; (300.0),(450.0),(600.0));
    call!(region4::saturation_temperature; (0.1),(1.0),(10.0));
    call!(region4::saturation_pressure_slope; (300.0),(450.0),(600.0));
    call!(region4::saturation_temperature_slope; (0.1),(1.0),(10.0));
    call!(region4::vaporization_enthalpy; (300.0),(450.0),(600.0));
    call!(b23::b23_pressure; (650.0),(700.0),(800.0));
    call!(b23::b23_temperature; (20.0),(40.0),(80.0));
    call!(surface::surface_tension; (300.0),(450.0),(600.0));
    call!(viscosity; (1.0,300.0),(100.0,500.0),(500.0,650.0));
    call!(conductivity::thermal_conductivity_background; (1.0,300.0),(100.0,500.0),(500.0,650.0));
    call!(conductivity_critical::thermal_conductivity; (3.0,300.0),(1.0,700.0),(25.0,650.0));
    call!(conductivity_critical::thermal_conductivity_rho_t; (500.0,650.0),(200.0,650.0),(500.0,750.0));
    call!(dielectric::dielectric_constant; (300.0,1000.0),(500.0,800.0),(700.0,100.0));
    call!(refractive::refractive_index; (300.0,1000.0,0.589),(500.0,800.0,0.5),(700.0,100.0,0.8));
    call!(select::region_of; (3.0,300.0),(0.1,500.0),(0.5,1500.0));
    call!(select::state_pt; (3.0,300.0),(0.1,500.0),(0.5,1500.0));
    call!(select::saturated_liquid; (300.0),(450.0),(600.0));
    call!(select::saturated_vapor; (300.0),(450.0),(600.0));
    call!(select::state_ph; (3.0,100.0),(1.0,3000.0),(10.0,3500.0));
    call!(select::state_ps; (3.0,0.5),(1.0,7.0),(10.0,7.0));
    call!(select::thermal_coefficients_pt; (3.0,300.0),(0.1,500.0),(1.0,700.0));
    call!(select::quality_ph; (0.1,1500.0),(1.0,2000.0),(10.0,2000.0));
    call!(select::quality_ps; (0.1,4.0),(1.0,5.0),(10.0,4.5));
    call!(select::wet_properties_px; (0.1,0.25),(1.0,0.5),(10.0,0.75));
}

/// Calls of the functions that the macro of `calls` cannot take: more than two arguments of other types, or a result of another form.
fn more_calls<T: Bits>(out: &mut Snapshot, typ: &str) {
    use ricemath_steam::{ionization, state_pairs};
    let f = T::from_f64;
    record_many(
        out,
        "ionization::ionization_pkw",
        typ,
        [(300.0, 1000.0), (500.0, 800.0), (600.0, 500.0)]
            .map(|(t, rho)| ionization::ionization_pkw(f(t), f(rho))),
    );
    record_many(
        out,
        "ionization::ionization_pkw_pt",
        typ,
        [(25.0, 300.0), (25.0, 500.0), (30.0, 600.0)]
            .map(|(p, t)| ionization::ionization_pkw_pt(f(p), f(t))),
    );
    record_many(
        out,
        "ionization::ionization_pkw_saturated_liquid",
        typ,
        [300.0, 450.0, 600.0].map(|t| ionization::ionization_pkw_saturated_liquid(f(t))),
    );
    record_many(
        out,
        "ionization::neutral_ph",
        typ,
        [(25.0, 300.0), (25.0, 500.0), (30.0, 600.0)]
            .map(|(p, t)| ionization::neutral_ph(f(p), f(t))),
    );
    record_many(
        out,
        "state_pairs::state_px",
        typ,
        [(0.1, 0.25), (1.0, 0.5), (10.0, 0.75)].map(|(p, x)| state_pairs::state_px(f(p), f(x))),
    );
    record_many(
        out,
        "state_pairs::state_tx",
        typ,
        [(300.0, 0.25), (450.0, 0.5), (600.0, 0.75)]
            .map(|(t, x)| state_pairs::state_tx(f(t), f(x))),
    );
}

/// Calls of the inverse functions: their inputs come from forward states, so that each one has a solution.
fn inverse_calls<T: Bits>(out: &mut Snapshot, typ: &str) -> Result<(), Error> {
    use ricemath_steam::{state_pairs, whole_task};
    let f = T::from_f64;
    // Inputs of the inverse functions come from forward states of the library, so that each one has a solution.
    let forward: [State<f64>; 3] = [
        ricemath_steam::region2(1.0, 700.0)?,
        ricemath_steam::region1(10.0, 300.0)?,
        ricemath_steam::region2(10.0, 900.0)?,
    ];
    let g = |x: f64| f(x);
    record_many(
        out,
        "state_pairs::state_ts",
        typ,
        forward.map(|s| state_pairs::state_ts(g(s.t), g(s.s))),
    );
    record_many(
        out,
        "state_pairs::state_tv",
        typ,
        forward.map(|s| state_pairs::state_tv(g(s.t), g(s.v))),
    );
    record_many(
        out,
        "state_pairs::state_trho",
        typ,
        forward.map(|s| state_pairs::state_trho(g(s.t), g(s.rho))),
    );
    record_many(
        out,
        "state_pairs::state_pv",
        typ,
        forward.map(|s| state_pairs::state_pv(g(s.p), g(s.v))),
    );
    record_many(
        out,
        "state_pairs::state_hs",
        typ,
        forward.map(|s| state_pairs::state_hs(g(s.h), g(s.s))),
    );
    record_many(
        out,
        "state_pairs::pressures_ts",
        typ,
        forward.map(|s| {
            state_pairs::pressures_ts(g(s.t), g(s.s))
                .map(|(first, second)| [first, second.unwrap_or_else(|| f(0.0))])
        }),
    );
    record_many(
        out,
        "whole_task::steam_state",
        typ,
        [(3.0, 300.0), (0.1, 500.0), (10.0, 900.0)]
            .map(|(p, t)| whole_task::steam_state(f(p), f(t)).map(|s| s.state)),
    );
    Ok(())
}

/// Calls of the functions that select by property name.
fn by_name_calls<T: Bits>(out: &mut Snapshot, typ: &str) {
    use ricemath_steam::by_name::{Property, property, property_text, state_from};
    let f = T::from_f64;
    record_many(
        out,
        "by_name::state_from",
        typ,
        [(10.0, 700.0), (3.0, 300.0), (0.1, 500.0)]
            .map(|(p, t)| state_from(Property::Pressure, f(p), Property::Temperature, f(t))),
    );
    record_many(
        out,
        "by_name::property",
        typ,
        [(10.0, 700.0), (3.0, 300.0), (0.1, 500.0)].map(|(p, t)| {
            property(
                Property::Density,
                Property::Pressure,
                f(p),
                Property::Temperature,
                f(t),
            )
        }),
    );
    record_many(
        out,
        "by_name::property_text",
        typ,
        [(10.0, 700.0), (3.0, 300.0), (0.1, 500.0)]
            .map(|(p, t)| property_text("D", "P", f(p), "T", f(t))),
    );
}

pub(crate) fn snapshot() -> Result<Snapshot, Box<dyn core::error::Error>> {
    let mut out = signatures()?;
    calls::<f64>(&mut out, "f64");
    calls::<f32>(&mut out, "f32");
    more_calls::<f64>(&mut out, "f64");
    more_calls::<f32>(&mut out, "f32");
    inverse_calls::<f64>(&mut out, "f64")?;
    inverse_calls::<f32>(&mut out, "f32")?;
    by_name_calls::<f64>(&mut out, "f64");
    by_name_calls::<f32>(&mut out, "f32");
    Ok(out)
}

pub(crate) fn render() -> Result<String, Box<dyn core::error::Error>> {
    let mut text = String::from(
        "# Generated by tools/oracle/gen_plain_api.py 1.0; compatibility bits, not an accuracy oracle.\n",
    );
    let current = snapshot()?;
    if let Some((name, error)) = current.iter().find(|(_, value)| value.starts_with("Err:")) {
        return Err(format!("{name}: {error}").into());
    }
    // Exercise the subset comparator in the generator as well as the tests.
    if !differences(&current, &current).is_empty() {
        return Err("snapshot mismatch".into());
    }
    for (key, value) in current {
        writeln!(text, "{key}\t{value}")?;
    }
    Ok(text)
}
