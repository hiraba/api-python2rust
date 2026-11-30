use qrcodegen::QrCode;
use std::fmt::Write;

pub fn svg(code: &QrCode, scale: i32, border: i32, dark: &str, light: &str) -> Vec<u8> {
    let modules = code.size() + 2 * border;
    let side = modules * scale;
    let mut path = String::new();
    for y in 0..code.size() {
        let mut x = 0;
        while x < code.size() {
            let start = x;
            while x < code.size() && code.get_module(x, y) {
                x += 1;
            }
            let run = x - start;
            if run > 0 {
                write!(path, "M{} {}h{run}v1h-{run}z", start + border, y + border).unwrap();
            }
            x += 1;
        }
    }
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}" viewBox="0 0 {modules} {modules}" shape-rendering="crispEdges"><rect width="{modules}" height="{modules}" fill="{light}"/><path d="{path}" fill="{dark}"/></svg>"#).into_bytes()
}

pub fn png(
    code: &QrCode,
    scale: i32,
    border: i32,
    palette: [u8; 6],
) -> Result<Vec<u8>, png::EncodingError> {
    let modules = code.size() + 2 * border;
    let side = (modules * scale) as usize;
    let stride = side.div_ceil(8);
    let mut pixels = vec![0; stride * side];
    for y in 0..code.size() {
        let first = (y + border) as usize * scale as usize * stride;
        let row = &mut pixels[first..first + stride];
        for x in 0..code.size() {
            if code.get_module(x, y) {
                let start = (x + border) as usize * scale as usize;
                for px in start..start + scale as usize {
                    row[px / 8] |= 0x80 >> (px % 8);
                }
            }
        }
        for repeat in 1..scale as usize {
            pixels.copy_within(first..first + stride, first + repeat * stride);
        }
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, side as u32, side as u32);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::One);
        encoder.set_palette(&palette[..]);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&pixels)?;
        writer.finish()?;
    }
    Ok(bytes)
}
