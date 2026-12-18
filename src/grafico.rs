use crate::nucleo::chart_bars;

pub fn grafico_svg() -> String {
    let bars = chart_bars();
    let top = bars.iter().map(|b| b.1).fold(1.0_f64, f64::max);
    let height = 64 + bars.len() * 52 + 24;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"920\" height=\"{}\" viewBox=\"0 0 920 {}\"><rect width=\"920\" height=\"{}\" rx=\"24\" fill=\"#0b1222\"/>",
        height, height, height);
    out.push_str("<text x=\"28\" y=\"40\" fill=\"#ffffff\" font-size=\"24\" font-weight=\"800\">ara1727 Volleyball Rotation Lab — demo</text>");
    for (i, (label, value)) in bars.iter().enumerate() {
        let y = 64 + i * 52;
        let w = 560.0 * value / top;
        out.push_str(&format!(
            "<text x=\"28\" y=\"{}\" fill=\"#c7d3ee\" font-size=\"17\">{}</text><rect x=\"230\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"8\" fill=\"#f87171\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#ffffff\" font-size=\"17\" font-weight=\"700\">{:.1}</text>",
            y + 22, label, y, w, 242.0 + w, y + 22, value));
    }
    out.push_str("</svg>\n");
    out
}
