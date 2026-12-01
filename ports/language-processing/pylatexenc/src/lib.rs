//! Convert Greek letter macros to Unicode.
//!
//! ```rust
//! use pylatexenc_greek_symbols::{greek_symbols, Input};
//! let input: Input = serde_json::from_str(r##"{"names":["alpha","varepsilon","Omega"]}"##)?;
//! let result = greek_symbols(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["α","ε","Ω"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub names: Vec<String>,
}

/// Accepts individual Greek letter macro names without the backslash, including the common variant forms.
pub fn greek_symbols(input: &Input) -> Result<Vec<String>, &'static str> {
    input
        .names
        .iter()
        .map(|s| {
            let c = match s.as_str() {
                "alpha" => 'α',
                "beta" => 'β',
                "gamma" => 'γ',
                "delta" => 'δ',
                "epsilon" => 'ϵ',
                "varepsilon" => 'ε',
                "zeta" => 'ζ',
                "eta" => 'η',
                "theta" => 'θ',
                "vartheta" => 'ϑ',
                "iota" => 'ι',
                "kappa" => 'κ',
                "lambda" => 'λ',
                "mu" => 'μ',
                "nu" => 'ν',
                "xi" => 'ξ',
                "pi" => 'π',
                "varpi" => 'ϖ',
                "rho" => 'ρ',
                "varrho" => 'ϱ',
                "sigma" => 'σ',
                "varsigma" => 'ς',
                "tau" => 'τ',
                "upsilon" => 'υ',
                "phi" => 'ϕ',
                "varphi" => 'φ',
                "chi" => 'χ',
                "psi" => 'ψ',
                "omega" => 'ω',
                "Gamma" => 'Γ',
                "Delta" => 'Δ',
                "Theta" => 'Θ',
                "Lambda" => 'Λ',
                "Xi" => 'Ξ',
                "Pi" => 'Π',
                "Sigma" => 'Σ',
                "Upsilon" => 'Υ',
                "Phi" => 'Φ',
                "Psi" => 'Ψ',
                "Omega" => 'Ω',
                _ => return Err("unknown Greek macro"),
            };
            Ok(c.to_string())
        })
        .collect()
}
