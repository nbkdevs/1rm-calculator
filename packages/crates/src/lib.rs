//! One Rep Max (1RM) calculator implementing Epley, Brzycki, Lombardi,
//! O'Conner, Mayhew, and Wathan formulas, plus training-load percentage tables.
//!
//! Online calculator: <https://dotscalculator.com/1rm-calculator>

/// Result of estimating a lifter's 1RM across six formulas.
#[derive(Debug, Clone, PartialEq)]
pub struct OneRmEstimate {
    pub epley: f64,
    pub brzycki: f64,
    pub lombardi: f64,
    pub oconner: f64,
    pub mayhew: f64,
    pub wathan: f64,
    pub average: f64,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Epley formula: w * (1 + r / 30)
pub fn epley(weight: f64, reps: u32) -> f64 {
    if reps <= 1 { return weight; }
    weight * (1.0 + (reps as f64) / 30.0)
}

/// Brzycki formula: w * (36 / (37 - r)) for reps < 37
pub fn brzycki(weight: f64, reps: u32) -> f64 {
    if reps <= 1 { return weight; }
    let r = (reps.min(36)) as f64;
    weight * (36.0 / (37.0 - r))
}

/// Lombardi formula: w * r^0.10
pub fn lombardi(weight: f64, reps: u32) -> f64 {
    if reps <= 1 { return weight; }
    weight * (reps as f64).powf(0.10)
}

/// O'Conner formula: w * (1 + 0.025 * r)
pub fn oconner(weight: f64, reps: u32) -> f64 {
    if reps <= 1 { return weight; }
    weight * (1.0 + 0.025 * (reps as f64))
}

/// Mayhew formula: (100 * w) / (52.2 + 41.9 * exp(-0.055 * r))
pub fn mayhew(weight: f64, reps: u32) -> f64 {
    if reps <= 1 { return weight; }
    (100.0 * weight) / (52.2 + 41.9 * (-0.055 * (reps as f64)).exp())
}

/// Wathan formula: (100 * w) / (48.8 + 53.8 * exp(-0.075 * r))
pub fn wathan(weight: f64, reps: u32) -> f64 {
    if reps <= 1 { return weight; }
    (100.0 * weight) / (48.8 + 53.8 * (-0.075 * (reps as f64)).exp())
}

/// Estimate 1RM using all six formulas and their arithmetic mean.
pub fn estimate_all(weight: f64, reps: u32) -> Result<OneRmEstimate, &'static str> {
    if !weight.is_finite() || weight <= 0.0 {
        return Err("weight must be positive");
    }
    if reps == 0 || reps > 30 {
        return Err("reps must be between 1 and 30");
    }
    let e = epley(weight, reps);
    let b = brzycki(weight, reps);
    let l = lombardi(weight, reps);
    let o = oconner(weight, reps);
    let m = mayhew(weight, reps);
    let w = wathan(weight, reps);
    let avg = (e + b + l + o + m + w) / 6.0;
    Ok(OneRmEstimate {
        epley: round2(e),
        brzycki: round2(b),
        lombardi: round2(l),
        oconner: round2(o),
        mayhew: round2(m),
        wathan: round2(w),
        average: round2(avg),
    })
}

/// Generate a percentage loading table from 100% down to 50% in 5% steps.
pub fn percentage_table(one_rm: f64) -> Vec<(u32, f64)> {
    (0..=10)
        .map(|i| {
            let pct = 100 - i * 5;
            (pct, round2(one_rm * (pct as f64) / 100.0))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimate_100kg_5reps() {
        let est = estimate_all(100.0, 5).unwrap();
        assert!((est.epley - 116.67).abs() < 0.05);
        assert!((est.brzycki - 112.50).abs() < 0.05);
        assert!(est.average > 113.0 && est.average < 118.0);
    }

    #[test]
    fn test_single_rep_returns_weight() {
        let est = estimate_all(140.0, 1).unwrap();
        assert_eq!(est.epley, 140.0);
        assert_eq!(est.average, 140.0);
    }

    #[test]
    fn test_percentage_table() {
        let tbl = percentage_table(200.0);
        assert_eq!(tbl.first(), Some(&(100, 200.0)));
        assert_eq!(tbl.last(), Some(&(50, 100.0)));
    }
}
