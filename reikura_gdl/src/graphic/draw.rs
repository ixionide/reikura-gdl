use reikura_util::image::{blend_premultiplied_color, get_alpha, make_transparent, premul_color};

use crate::graphic::Image;

#[inline]
pub fn rect<D: AsMut<[u32]>>(
    image: &mut Image<D>,
    color: u32,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    xor: bool,
) {
    let rows = image
        .buffer
        .as_mut()
        .chunks_exact_mut(image.width as usize)
        .skip(y as usize)
        .take(h as usize)
        .map(|row| &mut row[x as usize..][..w as usize]);

    if xor {
        let xor_color = make_transparent(color);
        for row in rows {
            for src_color in row {
                // should we premul the src_color here?
                *src_color ^= xor_color;
            }
        }
        return;
    }

    match get_alpha(color) {
        0x00 => (),
        0xFF => {
            for row in rows {
                row.fill(color);
            }
        }
        _ => {
            let color = premul_color(color);
            for row in rows {
                for dst_color in row {
                    *dst_color = blend_premultiplied_color(*dst_color, color);
                }
            }
        }
    }
}
