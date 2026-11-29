//! Numerische Statistik für die Gefüge-Standardbibliothek.

#[derive(Debug)]
pub struct Statistikfehler(pub String);

pub fn mittelwert(werte: &[f64]) -> Result<f64, Statistikfehler> {
    if werte.is_empty() {
        return Err(Statistikfehler("Die Folge ist leer.".into()));
    }
    Ok(werte.iter().sum::<f64>() / werte.len() as f64)
}

pub fn median(werte: &[f64]) -> Result<f64, Statistikfehler> {
    if werte.is_empty() {
        return Err(Statistikfehler("Die Folge ist leer.".into()));
    }
    let mut sortiert = werte.to_vec();
    sortiert.sort_by(|a, b| a.total_cmp(b));
    let n = sortiert.len();
    Ok(if n % 2 == 1 {
        sortiert[n / 2]
    } else {
        (sortiert[n / 2 - 1] + sortiert[n / 2]) / 2.0
    })
}

pub fn standardabweichung(werte: &[f64]) -> Result<f64, Statistikfehler> {
    if werte.len() < 2 {
        return Err(Statistikfehler(
            "Die Standardabweichung benötigt mindestens zwei Werte.".into(),
        ));
    }
    let m = mittelwert(werte)?;
    let varianz = werte.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (werte.len() - 1) as f64;
    Ok(varianz.sqrt())
}

pub fn korrelation(x: &[f64], y: &[f64]) -> Result<f64, Statistikfehler> {
    if x.len() != y.len() || x.len() < 2 {
        return Err(Statistikfehler(
            "Korrelation benötigt zwei gleich lange Folgen mit mindestens zwei Werten.".into(),
        ));
    }
    let mx = mittelwert(x)?;
    let my = mittelwert(y)?;
    let mut zx = 0.0;
    let mut zy = 0.0;
    let mut nxy = 0.0;
    for (a, b) in x.iter().zip(y) {
        zx += (a - mx).powi(2);
        zy += (b - my).powi(2);
        nxy += (a - mx) * (b - my);
    }
    let nenner = (zx * zy).sqrt();
    if nenner == 0.0 {
        return Err(Statistikfehler(
            "Die Korrelation ist für konstante Folgen nicht definiert.".into(),
        ));
    }
    Ok((nxy / nenner).clamp(-1.0, 1.0))
}

pub fn lineare_regression(x: &[f64], y: &[f64]) -> Result<(f64, f64), Statistikfehler> {
    if x.len() != y.len() || x.len() < 2 {
        return Err(Statistikfehler(
            "Regression benötigt zwei gleich lange Folgen mit mindestens zwei Werten.".into(),
        ));
    }
    let mx = mittelwert(x)?;
    let my = mittelwert(y)?;
    let mut zx = 0.0;
    let mut nxy = 0.0;
    for (a, b) in x.iter().zip(y) {
        zx += (a - mx).powi(2);
        nxy += (a - mx) * (b - my);
    }
    if zx == 0.0 {
        return Err(Statistikfehler(
            "Die Regression ist für konstante x-Werte nicht definiert.".into(),
        ));
    }
    let steigung = nxy / zx;
    let achsenabschnitt = my - steigung * mx;
    Ok((steigung, achsenabschnitt))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_und_streuung() {
        assert_eq!(median(&[3.0, 1.0, 2.0]).unwrap(), 2.0);
        assert!((standardabweichung(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]).unwrap()
            - 2.138089935299395)
            .abs()
            < 1e-9);
    }

    #[test]
    fn regression_und_korrelation() {
        let x = [1.0, 2.0, 3.0, 4.0];
        let y = [3.0, 5.0, 7.0, 9.0];
        let (m, b) = lineare_regression(&x, &y).unwrap();
        assert!((m - 2.0).abs() < 1e-9);
        assert!((b - 1.0).abs() < 1e-9);
        assert!((korrelation(&x, &y).unwrap() - 1.0).abs() < 1e-9);
    }
}
