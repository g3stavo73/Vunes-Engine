//! 2D rendering abstractions for Vunes Engine.
//!
//! `SoftwareRenderer` is the reference backend: deterministic, dependency-free
//! and testable headless. GPU backends can implement [`Renderer2D`] later
//! without changing the scene or C# APIs.

use vunes_core::{Color, Transform2D, Vec2, World};

/// Tightly packed RGBA8 image, row-major, origin at the top-left.
#[derive(Debug, Clone)]
pub struct Framebuffer {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Framebuffer {
    pub fn new(width: u32, height: u32) -> Self {
        assert!(width > 0 && height > 0, "framebuffer must be non-empty");
        Self {
            width,
            height,
            pixels: vec![0; (width as usize) * (height as usize) * 4],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn clear(&mut self, color: Color) {
        let [r, g, b, a] = to_rgba8(color);
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            *pixel = [r, g, b, a];
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let offset = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        Some([
            self.pixels[offset],
            self.pixels[offset + 1],
            self.pixels[offset + 2],
            self.pixels[offset + 3],
        ])
    }

    fn blend_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }
        let [sr, sg, sb, sa] = to_rgba8(color);
        if sa == 0 {
            return;
        }
        let offset = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        if sa == 255 {
            self.pixels[offset..offset + 4].copy_from_slice(&[sr, sg, sb, 255]);
            return;
        }
        let alpha = sa as u32;
        let inv = 255 - alpha;
        for (index, src) in [sr, sg, sb].into_iter().enumerate() {
            let dst = self.pixels[offset + index] as u32;
            self.pixels[offset + index] = ((src as u32 * alpha + dst * inv) / 255) as u8;
        }
        self.pixels[offset + 3] = 255;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteDraw {
    pub transform: Transform2D,
    pub size: Vec2,
    pub color: Color,
    pub layer: i32,
    pub visible: bool,
}

impl Default for SpriteDraw {
    fn default() -> Self {
        Self {
            transform: Transform2D::default(),
            size: Vec2::new(32.0, 32.0),
            color: Color::WHITE,
            layer: 0,
            visible: true,
        }
    }
}

pub trait Renderer2D {
    fn begin(&mut self, clear: Color);
    fn draw_sprite(&mut self, sprite: SpriteDraw);
    fn present(&mut self);
    fn framebuffer(&self) -> &Framebuffer;
}

#[derive(Debug, Default)]
pub struct SoftwareRenderer {
    framebuffer: Option<Framebuffer>,
    queue: Vec<(usize, SpriteDraw)>,
    sequence: usize,
}

impl SoftwareRenderer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            framebuffer: Some(Framebuffer::new(width, height)),
            queue: Vec::new(),
            sequence: 0,
        }
    }

    fn rasterize(&mut self, sprite: &SpriteDraw) {
        let Some(framebuffer) = self.framebuffer.as_mut() else {
            return;
        };
        if !sprite.visible
            || !sprite.transform.is_finite()
            || !sprite.size.is_finite()
            || sprite.size.x <= 0.0
            || sprite.size.y <= 0.0
            || !sprite.color.is_finite()
        {
            return;
        }

        let half = Vec2::new(sprite.size.x * 0.5, sprite.size.y * 0.5);
        let scale = sprite.transform.scale;
        if scale.x.abs() < f32::EPSILON || scale.y.abs() < f32::EPSILON {
            return;
        }
        let (sin, cos) = sprite.transform.rotation.sin_cos();
        let position = sprite.transform.position;

        let corners = [
            Vec2::new(-half.x, -half.y),
            Vec2::new(half.x, -half.y),
            Vec2::new(half.x, half.y),
            Vec2::new(-half.x, half.y),
        ];
        let mut min = Vec2::new(f32::INFINITY, f32::INFINITY);
        let mut max = Vec2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
        for corner in corners {
            let scaled = Vec2::new(corner.x * scale.x, corner.y * scale.y);
            let rotated = Vec2::new(
                scaled.x * cos - scaled.y * sin,
                scaled.x * sin + scaled.y * cos,
            );
            let world = position + rotated;
            min = Vec2::new(min.x.min(world.x), min.y.min(world.y));
            max = Vec2::new(max.x.max(world.x), max.y.max(world.y));
        }

        let start_x = min.x.floor().max(0.0) as u32;
        let start_y = min.y.floor().max(0.0) as u32;
        let end_x = (max.x.ceil() as i64).clamp(0, framebuffer.width as i64) as u32;
        let end_y = (max.y.ceil() as i64).clamp(0, framebuffer.height as i64) as u32;

        for y in start_y..end_y {
            for x in start_x..end_x {
                let sample = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - position;
                let local = Vec2::new(
                    (sample.x * cos + sample.y * sin) / scale.x,
                    (-sample.x * sin + sample.y * cos) / scale.y,
                );
                if local.x.abs() <= half.x && local.y.abs() <= half.y {
                    framebuffer.blend_pixel(x, y, sprite.color);
                }
            }
        }
    }
}

impl Renderer2D for SoftwareRenderer {
    fn begin(&mut self, clear: Color) {
        self.queue.clear();
        self.sequence = 0;
        if let Some(framebuffer) = self.framebuffer.as_mut() {
            framebuffer.clear(clear);
        }
    }

    fn draw_sprite(&mut self, sprite: SpriteDraw) {
        self.sequence += 1;
        self.queue.push((self.sequence, sprite));
    }

    fn present(&mut self) {
        let mut queue = std::mem::take(&mut self.queue);
        queue.sort_by_key(|(sequence, sprite)| (sprite.layer, *sequence));
        for (_, sprite) in queue {
            self.rasterize(&sprite);
        }
    }

    fn framebuffer(&self) -> &Framebuffer {
        self.framebuffer
            .as_ref()
            .expect("renderer has a framebuffer")
    }
}

/// Queues every visible sprite in the world, preserving entity id order.
pub fn draw_world(world: &World, renderer: &mut impl Renderer2D) {
    for id in world.ids() {
        if let (Some(transform), Some(sprite)) = (world.transform(id), world.sprite(id)) {
            renderer.draw_sprite(SpriteDraw {
                transform,
                size: sprite.size,
                color: sprite.color,
                layer: sprite.layer,
                visible: sprite.visible,
            });
        }
    }
}

fn to_rgba8(color: Color) -> [u8; 4] {
    let color = color.clamped();
    [
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8,
        (color.a * 255.0).round() as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use vunes_core::{Sprite, World};

    fn solid(width: u32, height: u32, color: Color) -> Framebuffer {
        let mut framebuffer = Framebuffer::new(width, height);
        framebuffer.clear(color);
        framebuffer
    }

    #[test]
    fn clear_fills_every_pixel() {
        let framebuffer = solid(4, 3, Color::rgba(1.0, 0.0, 0.0, 1.0));
        assert_eq!(framebuffer.pixel(0, 0), Some([255, 0, 0, 255]));
        assert_eq!(framebuffer.pixel(3, 2), Some([255, 0, 0, 255]));
        assert_eq!(framebuffer.pixel(4, 0), None);
    }

    #[test]
    fn unrotated_sprite_covers_its_rect() {
        let mut renderer = SoftwareRenderer::new(16, 16);
        renderer.begin(Color::BLACK);
        renderer.draw_sprite(SpriteDraw {
            transform: Transform2D {
                position: Vec2::new(8.0, 8.0),
                ..Transform2D::default()
            },
            size: Vec2::new(4.0, 4.0),
            color: Color::rgba(0.0, 1.0, 0.0, 1.0),
            ..SpriteDraw::default()
        });
        renderer.present();
        let framebuffer = renderer.framebuffer();
        assert_eq!(framebuffer.pixel(8, 8), Some([0, 255, 0, 255]));
        assert_eq!(framebuffer.pixel(0, 0), Some([0, 0, 0, 255]));
    }

    #[test]
    fn alpha_blending_mixes_colors() {
        let mut renderer = SoftwareRenderer::new(4, 4);
        renderer.begin(Color::BLACK);
        renderer.draw_sprite(SpriteDraw {
            transform: Transform2D {
                position: Vec2::new(2.0, 2.0),
                ..Transform2D::default()
            },
            size: Vec2::new(4.0, 4.0),
            color: Color::rgba(1.0, 1.0, 1.0, 0.5),
            ..SpriteDraw::default()
        });
        renderer.present();
        let [r, _, _, a] = renderer.framebuffer().pixel(2, 2).unwrap();
        assert!((r as i32 - 128).abs() <= 1);
        assert_eq!(a, 255);
    }

    #[test]
    fn higher_layers_draw_last() {
        let mut renderer = SoftwareRenderer::new(8, 8);
        renderer.begin(Color::BLACK);
        renderer.draw_sprite(SpriteDraw {
            transform: Transform2D {
                position: Vec2::new(4.0, 4.0),
                ..Transform2D::default()
            },
            size: Vec2::new(8.0, 8.0),
            color: Color::rgba(1.0, 0.0, 0.0, 1.0),
            layer: 0,
            visible: true,
        });
        renderer.draw_sprite(SpriteDraw {
            transform: Transform2D {
                position: Vec2::new(4.0, 4.0),
                ..Transform2D::default()
            },
            size: Vec2::new(8.0, 8.0),
            color: Color::rgba(0.0, 0.0, 1.0, 1.0),
            layer: 5,
            visible: true,
        });
        renderer.present();
        assert_eq!(renderer.framebuffer().pixel(4, 4), Some([0, 0, 255, 255]));
    }

    #[test]
    fn clipping_does_not_panic() {
        let mut renderer = SoftwareRenderer::new(8, 8);
        renderer.begin(Color::BLACK);
        renderer.draw_sprite(SpriteDraw {
            transform: Transform2D {
                position: Vec2::new(-4.0, -4.0),
                rotation: 0.7,
                ..Transform2D::default()
            },
            size: Vec2::new(20.0, 20.0),
            color: Color::WHITE,
            ..SpriteDraw::default()
        });
        renderer.present();
        assert_eq!(
            renderer.framebuffer().pixel(0, 0),
            Some([255, 255, 255, 255])
        );
    }

    #[test]
    fn invisible_and_degenerate_sprites_are_skipped() {
        let mut renderer = SoftwareRenderer::new(8, 8);
        renderer.begin(Color::BLACK);
        renderer.draw_sprite(SpriteDraw {
            visible: false,
            color: Color::WHITE,
            ..SpriteDraw::default()
        });
        renderer.draw_sprite(SpriteDraw {
            size: Vec2::new(0.0, 0.0),
            color: Color::WHITE,
            ..SpriteDraw::default()
        });
        renderer.present();
        assert_eq!(renderer.framebuffer().pixel(0, 0), Some([0, 0, 0, 255]));
    }

    #[test]
    fn draw_world_uses_entity_components() {
        let mut world = World::new();
        let id = world.spawn("Hero");
        world.set_transform(
            id,
            Transform2D {
                position: Vec2::new(4.0, 4.0),
                ..Transform2D::default()
            },
        );
        world.set_sprite(
            id,
            Some(Sprite {
                size: Vec2::new(8.0, 8.0),
                color: Color::rgba(0.0, 1.0, 0.0, 1.0),
                ..Sprite::default()
            }),
        );

        let mut renderer = SoftwareRenderer::new(8, 8);
        renderer.begin(Color::BLACK);
        draw_world(&world, &mut renderer);
        renderer.present();
        assert_eq!(renderer.framebuffer().pixel(4, 4), Some([0, 255, 0, 255]));
    }
}
