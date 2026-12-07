//! Pure conversion models for all 51 categories and 981 units from `gonvert 0.2.25`.

use molinux_core::resolve_asset;
use molinux_math::{EvalContext, eval_real, format_float, from_roman, to_roman};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct UnitsCatalog {
    pub categories: Vec<CategorySpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CategorySpec {
    pub category: String,
    pub base_unit: String,
    pub units: Vec<UnitSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UnitSpec {
    pub name: String,
    pub kind: String,
    pub arg: Value,
    pub symbol: String,
    pub description: String,
}

const EMBEDDED_CATALOG: &str =
    include_str!("../../../../../assets/apps/gonvert/gonvert_units.json");

/// Load the 51-category catalog, preferring system override path if installed.
pub fn load_catalog() -> UnitsCatalog {
    if let Some(p) = resolve_asset(&[
        "/usr/share/gonvert/gonvert_units.json",
        "assets/apps/gonvert/gonvert_units.json",
    ]) {
        if let Ok(text) = std::fs::read_to_string(p) {
            if let Ok(cat) = serde_json::from_str(&text) {
                return cat;
            }
        }
    }
    serde_json::from_str(EMBEDDED_CATALOG).expect("Valid embedded gonvert_units.json")
}

/// Numeric or base/roman input converted into canonical category base (`f64`).
pub fn to_base(unit: &UnitSpec, input: &str) -> Result<f64, String> {
    let raw = input.trim();
    if raw.is_empty() {
        return Err("Vacío".to_string());
    }
    match unit.kind.as_str() {
        "b" => {
            let radix = unit.arg.as_u64().unwrap_or(10) as u32;
            parse_base_str(raw, radix).map(|n| n as f64)
        }
        "r" => from_roman(raw).map(|v| v as f64).map_err(|e| e.message),
        other => {
            let v: f64 = raw.parse().map_err(|_| "Número inválido".to_string())?;
            to_base_numeric(other, &unit.arg, v)
        }
    }
}

/// Convert canonical category base (`f64`) back into target unit string.
pub fn from_base(unit: &UnitSpec, base_val: f64) -> String {
    match unit.kind.as_str() {
        "b" => {
            let radix = unit.arg.as_u64().unwrap_or(10) as u32;
            let iv = base_val.round().max(0.0) as u64;
            molinux_math::format_base_padded(iv, radix)
        }
        "r" => {
            let iv = base_val.round();
            if (1.0..4000.0).contains(&iv) {
                to_roman(iv as u32).unwrap_or_else(|_| "—".to_string())
            } else {
                "—".to_string()
            }
        }
        other => match from_base_numeric(other, &unit.arg, base_val) {
            Ok(v) => format_float(v),
            Err(_) => "—".to_string(),
        },
    }
}

fn parse_base_str(s: &str, radix: u32) -> Result<u64, String> {
    const ALPH: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let r = radix.clamp(2, 62) as u64;
    let mut acc = 0_u64;
    for ch in s.chars() {
        let pos = ALPH
            .find(ch)
            .ok_or_else(|| format!("Dígito '{ch}' inválido para base {radix}"))? as u64;
        if pos >= r {
            return Err(format!("Dígito '{ch}' fuera de base {radix}"));
        }
        acc = acc
            .checked_mul(r)
            .and_then(|v| v.checked_add(pos))
            .ok_or_else(|| "Desbordamiento entero".to_string())?;
    }
    Ok(acc)
}

fn as_f64(v: &Value) -> Result<f64, String> {
    v.as_f64()
        .ok_or_else(|| "Argumento numérico faltante".to_string())
}

fn pair_f64(v: &Value) -> Result<(f64, f64), String> {
    let arr = v.as_array().ok_or("Se esperaba tupla de 2")?;
    Ok((as_f64(&arr[0])?, as_f64(&arr[1])?))
}

fn seg_pairs(v: &Value) -> Result<Vec<(f64, f64)>, String> {
    let arr = v.as_array().ok_or("Se esperaba lista de segmentos")?;
    arr.iter().map(pair_f64).collect()
}

fn interp(val: f64, in0: f64, in1: f64, out0: f64, out1: f64) -> f64 {
    let gain = (out1 - out0) / (in1 - in0);
    let offset = out0 - gain * in0;
    gain * val + offset
}

fn to_base_numeric(kind: &str, arg: &Value, v: f64) -> Result<f64, String> {
    match kind {
        "m" => Ok(v * as_f64(arg)?),
        "inv" => {
            if v == 0.0 {
                Ok(0.0)
            } else {
                Ok(as_f64(arg)? / v)
            }
        }
        "gof" => {
            let (gain, off) = pair_f64(arg)?;
            Ok(v * gain + off)
        }
        "ofg" => {
            let (off, gain) = pair_f64(arg)?;
            Ok((v + off) * gain)
        }
        "slo" => {
            let ps = seg_pairs(arg)?;
            Ok(interp(v, ps[0].0, ps[0].1, ps[1].0, ps[1].1))
        }
        "dso" => {
            let ps = seg_pairs(arg)?;
            if v >= ps[0].0 && v <= ps[0].1 {
                Ok(interp(v, ps[0].0, ps[0].1, ps[1].0, ps[1].1))
            } else if v >= ps[2].0 && v <= ps[2].1 {
                Ok(interp(v, ps[2].0, ps[2].1, ps[3].0, ps[3].1))
            } else {
                Ok(0.0)
            }
        }
        "f" => {
            let arr = arg.as_array().ok_or("Se esperaban 2 fórmulas")?;
            let expr = arr[0].as_str().ok_or("Fórmula inválida")?;
            let ctx = EvalContext {
                x: Some(v),
                ..Default::default()
            };
            eval_real(expr, &ctx).map_err(|e| e.message)
        }
        _ => Err(format!("Tipo de fórmula desconocido: {kind}")),
    }
}

fn from_base_numeric(kind: &str, arg: &Value, v: f64) -> Result<f64, String> {
    match kind {
        "m" => {
            let m = as_f64(arg)?;
            Ok(if m == 0.0 { 0.0 } else { v / m })
        }
        "inv" => {
            if v == 0.0 {
                Ok(0.0)
            } else {
                Ok(as_f64(arg)? / v)
            }
        }
        "gof" => {
            let (gain, off) = pair_f64(arg)?;
            Ok(if gain == 0.0 { 0.0 } else { (v - off) / gain })
        }
        "ofg" => {
            let (off, gain) = pair_f64(arg)?;
            Ok(if gain == 0.0 { 0.0 } else { (v / gain) - off })
        }
        "slo" => {
            let ps = seg_pairs(arg)?;
            Ok(interp(v, ps[1].0, ps[1].1, ps[0].0, ps[0].1))
        }
        "dso" => {
            let ps = seg_pairs(arg)?;
            if v >= ps[1].0 && v <= ps[1].1 {
                Ok(interp(v, ps[1].0, ps[1].1, ps[0].0, ps[0].1))
            } else if v >= ps[3].0 && v <= ps[3].1 {
                Ok(interp(v, ps[3].0, ps[3].1, ps[2].0, ps[2].1))
            } else {
                Ok(0.0)
            }
        }
        "f" => {
            let arr = arg.as_array().ok_or("Se esperaban 2 fórmulas")?;
            let expr = arr[1].as_str().ok_or("Fórmula inversa inválida")?;
            let ctx = EvalContext {
                x: Some(v),
                ..Default::default()
            };
            eval_real(expr, &ctx).map_err(|e| e.message)
        }
        _ => Err(format!("Tipo desconocido: {kind}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_51_categories_and_converts_temperature_and_length() {
        let cat = load_catalog();
        assert_eq!(cat.categories.len(), 51);
        let total: usize = cat.categories.iter().map(|c| c.units.len()).sum();
        assert_eq!(total, 981);

        let temp = cat
            .categories
            .iter()
            .find(|c| c.category.eq_ignore_ascii_case("Temperature"))
            .unwrap();
        let celsius = temp
            .units
            .iter()
            .find(|u| u.symbol == "°C")
            .unwrap();
        let fahr = temp
            .units
            .iter()
            .find(|u| u.symbol == "°F")
            .unwrap();
        let base_k = to_base(celsius, "100").unwrap();
        assert!((base_k - 373.15).abs() < 1e-6);
        let f_out: f64 = from_base(fahr, base_k).parse().unwrap();
        assert!((f_out - 212.0).abs() < 1e-6);

        let len = cat
            .categories
            .iter()
            .find(|c| c.category.eq_ignore_ascii_case("Length"))
            .unwrap();
        let km = len.units.iter().find(|u| u.symbol == "km").unwrap();
        let m = len.units.iter().find(|u| u.symbol == "m").unwrap();
        let meters: f64 = from_base(m, to_base(km, "2.5").unwrap()).parse().unwrap();
        assert!((meters - 2500.0).abs() < 1e-6);
    }
}
