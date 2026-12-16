//! Bound the multisampled intermediate of a transparent, retained 2D frame.
//! The host still gets a full-sized texture, cleared on every redraw.
use crate::mesh::as_mesh;
use ruffle_render::bitmap::{PixelRegion, PixelSnapping};
use ruffle_render::commands::{Command, CommandList};
use ruffle_render::matrix::Matrix;
use swf::Twips;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounds {
    min: [f32; 2],
    max: [f32; 2],
}

impl Bounds {
    pub const EMPTY: Self = Self {
        min: [f32::INFINITY; 2],
        max: [f32::NEG_INFINITY; 2],
    };

    pub fn include(&mut self, x: f32, y: f32) {
        self.min[0] = self.min[0].min(x);
        self.min[1] = self.min[1].min(y);
        self.max[0] = self.max[0].max(x);
        self.max[1] = self.max[1].max(y);
    }

    fn transformed(self, m: Matrix) -> Option<Self> {
        if self.min[0] > self.max[0] {
            return Some(Self::EMPTY);
        }
        let mut out = Self::EMPTY;
        for x in [self.min[0], self.max[0]] {
            for y in [self.min[1], self.max[1]] {
                let px = m.a * x + m.c * y + m.tx.to_pixels() as f32;
                let py = m.b * x + m.d * y + m.ty.to_pixels() as f32;
                if !px.is_finite() || !py.is_finite() {
                    return None;
                }
                out.include(px, py);
            }
        }
        Some(out)
    }

    // Round outwards and leave one pixel for differences in GPU rounding.
    fn region(self, w: u32, h: u32) -> Option<PixelRegion> {
        let axis = |low: f32, high: f32, limit: u32| {
            let lo = ((low.floor() - 1.) as u32).min(limit);
            let hi = ((high.ceil() + 1.) as u32).min(limit);
            (lo, hi.saturating_sub(lo))
        };
        let (x, width) = axis(self.min[0], self.max[0], w);
        let (y, height) = axis(self.min[1], self.max[1], h);
        // Pool just three sizes across players: a thin strip, a compact panel
        // and a wider band. No texture allocation per distinct content size.
        let (cw, ch) = [(w, h / 8), (w / 2, h / 2), (w, h / 2)]
            .into_iter()
            .find(|&(cw, ch)| cw > 0 && ch > 0 && width <= cw && height <= ch)?;
        Some(PixelRegion::for_region(
            x.min(w - cw),
            y.min(h - ch),
            cw,
            ch,
        ))
    }
}

/// Work on the submitted list only. Leave it intact on fallback, in particular for
/// 3D, emulated lines and nested surfaces that need their own coordinate spaces.
pub(crate) fn crop(list: &mut CommandList, size: wgpu::Extent3d) -> Option<PixelRegion> {
    let mut bounds = Bounds::EMPTY;
    let mut stencil = false;
    for command in &list.commands {
        let (matrix, local) = match command {
            Command::RenderShape { shape, transform }
                if transform.tz == 0. && transform.perspective_projection.is_none() =>
            {
                (transform.matrix, as_mesh(shape).bounds)
            }
            Command::RenderBitmap {
                transform,
                region,
                pixel_snapping,
                ..
            } if transform.tz == 0. && transform.perspective_projection.is_none() => {
                let mut m = transform.matrix;
                pixel_snapping.apply(&mut m);
                (
                    m,
                    Bounds {
                        min: [0.; 2],
                        max: [region.width() as f32, region.height() as f32],
                    },
                )
            }
            Command::DrawRect { matrix, .. } => (
                *matrix,
                Bounds {
                    min: [0.; 2],
                    max: [1.; 2],
                },
            ),
            Command::PushMask | Command::DeactivateMask => {
                stencil = true;
                continue;
            }
            Command::ActivateMask | Command::PopMask => {
                stencil = false;
                continue;
            }
            _ => return None,
        };
        // Rebasing an extreme translation could underflow a signed twip coordinate.
        if matrix.tx.get() < i32::MIN / 2 || matrix.ty.get() < i32::MIN / 2 {
            return None;
        }
        // Stencil draws write no color. They still move with the masked content below.
        if !stencil {
            let item = local.transformed(matrix)?;
            if item.max[0] >= -1.
                && item.max[1] >= -1.
                && item.min[0] <= size.width as f32 + 1.
                && item.min[1] <= size.height as f32 + 1.
            {
                bounds.include(item.min[0], item.min[1]);
                bounds.include(item.max[0], item.max[1]);
            }
        }
    }
    let region = bounds.region(size.width, size.height)?;
    if region.x_min == 0 && region.y_min == 0 {
        return Some(region);
    }
    let x = Twips::from_pixels(region.x_min as f64);
    let y = Twips::from_pixels(region.y_min as f64);
    for command in &mut list.commands {
        let matrix = match command {
            Command::RenderShape { transform, .. } => &mut transform.matrix,
            Command::RenderBitmap {
                transform,
                pixel_snapping,
                ..
            } => {
                // Snap in stage space first, including half-pixel ties.
                pixel_snapping.apply(&mut transform.matrix);
                *pixel_snapping = PixelSnapping::Never;
                &mut transform.matrix
            }
            Command::DrawRect { matrix, .. } => matrix,
            _ => continue,
        };
        matrix.tx -= x;
        matrix.ty -= y;
    }
    Some(region)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruffle_render::commands::CommandHandler;
    use swf::Color;

    fn rect(x: f64, y: f64, w: f32, h: f32) -> Matrix {
        Matrix::create_box(w, h, Twips::from_pixels(x), Twips::from_pixels(y))
    }

    const SIZE: wgpu::Extent3d = wgpu::Extent3d {
        width: 801,
        height: 603,
        depth_or_array_layers: 1,
    };

    #[test]
    fn rotated_and_mirrored_geometry_includes_all_corners() {
        let mut m = rect(20., 15., -2., -3.);
        m.b = 1.;
        m.c = 4.;
        let b = Bounds {
            min: [-1., -2.],
            max: [3., 5.],
        }
        .transformed(m)
        .unwrap();
        assert_eq!(b.min, [6., -1.]);
        assert_eq!(b.max, [42., 24.]);
    }

    #[test]
    fn keep_stage_coordinates_on_fallback() {
        let mut list = CommandList::new();
        list.draw_rect(Color::WHITE, rect(792., 599., 50., 40.));
        list.draw_rect(Color::WHITE, rect(-10., -20., 50., 40.));
        let original = list.fingerprint();
        assert!(crop(&mut list, SIZE).is_none());
        assert_eq!(list.fingerprint(), original);
        list.commands.pop();
        list.draw_line(Color::WHITE, Matrix::IDENTITY);
        let original = list.fingerprint();
        assert!(crop(&mut list, SIZE).is_none());
        assert_eq!(list.fingerprint(), original);
    }

    #[test]
    fn a_full_stage_stencil_does_not_expand_the_color_region() {
        let mut list = CommandList::new();
        list.push_mask();
        list.draw_rect(Color::WHITE, rect(0., 0., 801., 603.));
        list.activate_mask();
        list.draw_rect(Color::WHITE, rect(588., 450., 40., 60.));
        list.deactivate_mask();
        list.draw_rect(Color::WHITE, rect(0., 0., 801., 603.));
        list.pop_mask();
        let r = crop(&mut list, SIZE).unwrap();
        assert!(r.x_min <= 588 && r.x_max >= 628 && r.y_min <= 450 && r.y_max >= 510);
    }

    #[test]
    fn rebase_mask_and_art_together_at_bottom_right() {
        let mut list = CommandList::new();
        list.push_mask();
        list.draw_rect(Color::WHITE, rect(779., 570., 40., 60.));
        list.activate_mask();
        list.draw_rect(Color::WHITE, rect(790., 572., 40., 100.));
        let r = crop(&mut list, SIZE).unwrap();
        assert_eq!((r.x_max, r.y_max), (SIZE.width, SIZE.height));
        let Command::DrawRect { matrix: mask, .. } = list.commands[1] else {
            panic!()
        };
        let Command::DrawRect { matrix: art, .. } = list.commands[3] else {
            panic!()
        };
        assert_eq!(mask.tx.to_pixels() + r.x_min as f64, 779.);
        assert_eq!(art.ty.to_pixels() + r.y_min as f64, 572.);
    }
}
