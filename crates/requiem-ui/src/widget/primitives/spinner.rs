use std::time::Instant;

use skia_safe::{
    Canvas,
    Color,
    Paint,
    RRect,
    Rect,
};

use crate::{
    paint as crate_paint,
    style::ComputedStyle,
    widget::{
        AbsoluteRect,
        Widget,
    },
};

const DOT: f32 = 6.0;
const GAP: f32 = 2.0;
const PERIOD_SECS: f32 = 1.4;
const STAGGER_SECS: f32 = 0.2;

pub struct PulsingEllipsisWidget {
    color: Color,
    scale: f32,
    started: Instant,
}

impl PulsingEllipsisWidget {
    #[must_use]
    pub fn new(
        color: Color,
        scale: f32,
    ) -> Self {
        Self {
            color,
            scale,
            started: Instant::now(),
        }
    }
}

fn ease_in_out(t: f32) -> f32 {
    t * t * 2.0f32.mul_add(-t, 3.0)
}

impl Widget for PulsingEllipsisWidget {
    fn measure(
        &self,
        _known: taffy::Size<Option<f32>>,
        _available: taffy::Size<taffy::AvailableSpace>,
    ) -> taffy::Size<f32> {
        taffy::Size {
            width: 28.0 * self.scale,
            height: DOT * self.scale,
        }
    }

    fn paint(
        &self,
        canvas: &Canvas,
        rect: AbsoluteRect,
        _style: &ComputedStyle,
    ) {
        let elapsed = self.started.elapsed().as_secs_f32();
        let total = 2.0f32.mul_add(GAP, 3.0 * DOT) * self.scale;
        let mut x = rect.x + (rect.width - total) / 2.0;
        let cy = rect.y + rect.height / 2.0;
        for i in 0..3 {
            let phase = ((i as f32).mul_add(-STAGGER_SECS, elapsed) / PERIOD_SECS)
                .rem_euclid(1.0);

            let k = ease_in_out(if phase < 0.5 {
                phase * 2.0
            } else {
                (1.0 - phase) * 2.0
            });
            let opacity = 0.7f32.mul_add(-k, 1.0);
            let size = DOT * self.scale * 0.2f32.mul_add(-k, 1.0);
            let cx = x + DOT * self.scale / 2.0;
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            paint.set_color(
                self.color
                    .with_a((self.color.a() as f32 * opacity) as u8),
            );
            let dot =
                Rect::from_xywh(cx - size / 2.0, cy - size / 2.0, size, size);
            canvas.draw_rrect(
                RRect::new_rect_xy(dot, size / 2.0, size / 2.0),
                &paint,
            );
            x = (DOT + GAP).mul_add(self.scale, x);
        }
        crate_paint::animate_region(
            canvas,
            Rect::from_xywh(rect.x, rect.y, rect.width, rect.height),
        );
    }
}
