use crate::gfx::{Color, Painter, Rect};
use std::f32::consts::PI;
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW,
    D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1LinearGradientBrush, ID2D1RadialGradientBrush, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows_numerics::Vector2;

#[inline]
fn pt(x: f32, y: f32) -> Vector2 {
    Vector2::new(x, y)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mood {
    Idle,
    Blink,
    DoubleBlink,
    WinkHop,
    Giggle,
    CuriousLeft,
    CuriousRight,
    Yawn,
    Sleep,
}

/// 120 FPS Pixar-style procedural Tishrīn mascot.
/// Strictly faithful to the original terracotta smiling Arabic **ت** + leaf mark (no wordmark),
/// elevated with 3D clay-like shading, eye catchlights, volume-preserving squash & stretch,
/// damped spring-physics leaf motion, live cursor eye-tracking, and an autonomous mood loop.
pub struct MascotAnim {
    t: f32,
    mood: Mood,
    mood_t: f32,
    mood_dur: f32,
    next_mood_in: f32,
    rng: u32,
    // Secondary physics for leaf wag (spring-damper)
    leaf_angle: f32,
    leaf_vel: f32,
    // Smooth cursor gaze (-1..1)
    look_x: f32,
    look_y: f32,
    // Smooth hover delight factor (0..1)
    hover_mix: f32,
    was_hovered: bool,
    // Previous vertical offset for velocity-coupled leaf drag
    prev_y: f32,
    // Smooth squash/stretch
    sx: f32,
    sy: f32,
    rot: f32,
    bob_y: f32,
    // Expressive eye parameters
    left_open: f32,  // 1 = full dot, 0 = closed line, -1 = happy arc ^
    right_open: f32,
    smile_depth: f32, // 0 = neutral, +1 = deep grin, -0.5 = yawn dip
}

impl Default for MascotAnim {
    fn default() -> Self {
        Self::new()
    }
}

impl MascotAnim {
    pub fn new() -> Self {
        Self {
            t: 0.0,
            mood: Mood::Idle,
            mood_t: 0.0,
            mood_dur: 1.0,
            next_mood_in: 2.2,
            rng: 0x5449_5348,
            leaf_angle: 0.0,
            leaf_vel: 0.0,
            look_x: 0.0,
            look_y: 0.0,
            hover_mix: 0.0,
            was_hovered: false,
            prev_y: 0.0,
            sx: 1.0,
            sy: 1.0,
            rot: 0.0,
            bob_y: 0.0,
            left_open: 1.0,
            right_open: 1.0,
            smile_depth: 0.0,
        }
    }

    fn rand01(&mut self) -> f32 {
        // Fast xorshift32
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32) / (u32::MAX as f32)
    }

    fn pick_next_mood(&mut self, sleepy: bool) {
        if sleepy {
            let r = self.rand01();
            if r < 0.35 {
                self.mood = Mood::Yawn;
                self.mood_dur = 2.0;
                self.next_mood_in = 7.0 + self.rand01() * 5.0;
            } else {
                self.mood = Mood::Sleep;
                self.mood_dur = 4.5 + self.rand01() * 4.0;
                self.next_mood_in = 0.6;
            }
            self.mood_t = 0.0;
            return;
        }
        let r = self.rand01();
        if r < 0.32 {
            self.mood = Mood::Blink;
            self.mood_dur = 0.19;
        } else if r < 0.46 {
            self.mood = Mood::DoubleBlink;
            self.mood_dur = 0.44;
        } else if r < 0.64 {
            self.mood = Mood::WinkHop;
            self.mood_dur = 1.15;
        } else if r < 0.78 {
            self.mood = Mood::Giggle;
            self.mood_dur = 0.92;
        } else if r < 0.89 {
            self.mood = Mood::CuriousLeft;
            self.mood_dur = 1.45;
        } else {
            self.mood = Mood::CuriousRight;
            self.mood_dur = 1.45;
        }
        self.mood_t = 0.0;
        self.next_mood_in = 1.9 + self.rand01() * 2.8;
    }

    pub fn step(
        &mut self,
        dt: f32,
        screen_cx: f32,
        screen_cy: f32,
        hovered: bool,
        music_playing: bool,
        sleepy: bool,
    ) {
        let dt = dt.clamp(0.001, 0.04);
        self.t += dt;

        // Hover perk-up triggers an instant joyful WinkHop!
        if hovered && !self.was_hovered && !sleepy && !music_playing {
            self.mood = Mood::WinkHop;
            self.mood_t = 0.0;
            self.mood_dur = 1.05;
            self.next_mood_in = 2.6;
        }
        self.was_hovered = hovered;
        let h_target = if hovered { 1.0 } else { 0.0 };
        self.hover_mix += (h_target - self.hover_mix) * (dt * 10.0).min(1.0);

        // Live global cursor eye-tracking (subtle, natural, zero hook needed)
        let (mut tx, mut ty) = (0.0f32, 0.0f32);
        if !sleepy {
            let mut cp = POINT::default();
            if unsafe { GetCursorPos(&mut cp) }.is_ok() {
                let dx = cp.x as f32 - screen_cx;
                let dy = cp.y as f32 - screen_cy;
                tx = (dx / 380.0).clamp(-1.0, 1.0);
                ty = (dy / 260.0).clamp(-1.0, 1.0);
            }
        }
        // Subtle head glances during curious tilt moods
        if self.mood == Mood::CuriousLeft {
            tx = -0.85;
            ty = -0.15;
        } else if self.mood == Mood::CuriousRight {
            tx = 0.85;
            ty = -0.10;
        }
        let gaze_k = (dt * 11.0).min(1.0);
        self.look_x += (tx - self.look_x) * gaze_k;
        self.look_y += (ty - self.look_y) * gaze_k;

        // Advance mood state machine
        if music_playing {
            self.mood = Mood::Idle;
        } else if self.mood == Mood::Idle {
            self.next_mood_in -= dt;
            if self.next_mood_in <= 0.0 {
                self.pick_next_mood(sleepy);
            }
        } else {
            self.mood_t += dt;
            if self.mood_t >= self.mood_dur {
                self.mood = if sleepy { Mood::Sleep } else { Mood::Idle };
                self.mood_t = 0.0;
                if sleepy {
                    self.next_mood_in = 5.0 + self.rand01() * 5.0;
                    self.mood_dur = 4.0 + self.rand01() * 4.0;
                }
            }
        }

        // Compute target squash/stretch, bob, tilt, smile & eyes from current mood
        let mut target_sy = 1.0 + (self.t * 2.5).sin() * 0.032;
        let mut target_bob = (self.t * 2.5).sin() * 0.85;
        let mut target_rot = self.look_x * 0.055; // subtle head turn toward mouse (~3°)
        let mut target_l = 1.0;
        let mut target_r = 1.0;
        let mut target_smile = 0.0;
        let mut leaf_drive = (self.t * 2.5 - 0.65).sin() * 0.11;

        if music_playing {
            // Energetic Pixar music groove (122 BPM feel)
            let beat = self.t * 6.45;
            let bounce = beat.sin().abs();
            target_bob = -bounce * 3.1 + 1.0;
            target_sy = 0.90 + bounce * 0.22;
            target_rot = (beat * 0.5).sin() * 0.17;
            target_smile = 0.42 + bounce * 0.28;
            target_l = if (beat % (4.0 * PI)) < 0.7 { -1.0 } else { 1.0 };
            target_r = target_l;
            leaf_drive = (beat * 0.5 + 0.5).sin() * 0.34;
        } else {
            let p = (self.mood_t / self.mood_dur.max(0.01)).clamp(0.0, 1.0);
            match self.mood {
                Mood::Idle => {
                    target_smile = self.hover_mix * 0.35;
                }
                Mood::Blink => {
                    // Rapid crisp close -> hold -> bounce open
                    let close = if p < 0.45 {
                        1.0 - (p / 0.45)
                    } else {
                        ((p - 0.45) / 0.55).powf(0.8)
                    };
                    target_l = close;
                    target_r = close;
                    target_sy = 1.0 - (1.0 - close) * 0.05;
                }
                Mood::DoubleBlink => {
                    let wave = if p < 0.38 {
                        let q = p / 0.38;
                        (q * PI).sin()
                    } else if p > 0.55 && p < 0.93 {
                        let q = (p - 0.55) / 0.38;
                        (q * PI).sin()
                    } else {
                        0.0
                    };
                    target_l = 1.0 - wave;
                    target_r = 1.0 - wave;
                }
                Mood::WinkHop => {
                    // 0..0.16 anticipation crouch
                    // 0.16..0.38 joyful launch stretch + wink
                    // 0.38..0.72 floating wink hold
                    // 0.72..0.88 cushioned landing squash
                    // 0.88..1.00 spring settle
                    if p < 0.16 {
                        let q = p / 0.16;
                        target_sy = 1.0 - q * 0.22;
                        target_bob = q * 2.0;
                        leaf_drive = -0.25 * q;
                    } else if p < 0.72 {
                        let q = (p - 0.16) / 0.56;
                        let arc = (q * PI).sin();
                        target_bob = -arc * 5.2;
                        target_sy = if q < 0.28 {
                            1.0 + (q / 0.28) * 0.22
                        } else {
                            1.0 + 0.08 * arc
                        };
                        target_rot = -0.10 * arc;
                        target_l = -1.0; // cheeky happy wink!
                        target_r = 1.08;
                        target_smile = 0.78 * arc;
                        leaf_drive = 0.38 * arc;
                    } else if p < 0.88 {
                        let q = (p - 0.72) / 0.16;
                        let sq = (q * PI).sin();
                        target_sy = 1.0 - sq * 0.20;
                        target_bob = sq * 1.8;
                        leaf_drive = -0.32 * sq;
                    }
                }
                Mood::Giggle => {
                    let g = (p * 4.0 * PI).sin().abs();
                    let env = (p * PI).sin();
                    target_bob = -g * 2.6 * env;
                    target_sy = 0.94 + g * 0.14 * env;
                    target_rot = (p * 2.0 * PI).sin() * 0.09 * env;
                    target_l = -1.0; // ^ ^ giggle squint!
                    target_r = -1.0;
                    target_smile = 0.92 * env;
                    leaf_drive = (p * 4.0 * PI).sin() * 0.32 * env;
                }
                Mood::CuriousLeft => {
                    let env = (p * PI).sin().powf(0.5);
                    target_rot = -0.18 * env;
                    target_sy = 1.0 + 0.04 * env;
                    leaf_drive = -0.22 * env;
                    target_smile = 0.18 * env;
                }
                Mood::CuriousRight => {
                    let env = (p * PI).sin().powf(0.5);
                    target_rot = 0.18 * env;
                    target_sy = 1.0 + 0.04 * env;
                    leaf_drive = 0.26 * env;
                    target_smile = 0.18 * env;
                }
                Mood::Yawn => {
                    let env = (p * PI).sin();
                    target_sy = 1.0 + 0.10 * env;
                    target_bob = -1.0 * env;
                    target_l = (1.0 - env * 1.8).clamp(-1.0, 1.0);
                    target_r = target_l;
                    target_smile = -0.55 * env; // cute yawn dip!
                    leaf_drive = -0.30 * env;
                }
                Mood::Sleep => {
                    let br = (self.t * 1.15).sin();
                    target_sy = 0.96 + br * 0.045;
                    target_bob = br * 0.7 + 0.8;
                    target_rot = 0.05;
                    target_l = 0.0; // calm closed sleeping arcs (u u)
                    target_r = 0.0;
                    target_smile = -0.15;
                    leaf_drive = -0.24 + br * 0.06;
                }
            }
        }

        // Smooth interpolation for silky 120 FPS motion
        let k = (dt * 18.0).min(1.0);
        self.sy += (target_sy - self.sy) * k;
        // True volume-preserving Pixar squash & stretch!
        self.sx = 1.0 / self.sy.max(0.70).sqrt();
        self.bob_y += (target_bob - self.bob_y) * k;
        self.rot += (target_rot - self.rot) * (dt * 13.0).min(1.0);
        self.smile_depth += (target_smile - self.smile_depth) * (dt * 14.0).min(1.0);
        self.left_open = target_l;
        self.right_open = target_r;

        // Damped spring physics for the leaf (lags behind vertical velocity!)
        let vy = (self.bob_y - self.prev_y) / dt;
        self.prev_y = self.bob_y;
        let target_leaf = (leaf_drive + vy * 0.0040).clamp(-0.36, 0.36);
        let accel = (target_leaf - self.leaf_angle) * 190.0 - self.leaf_vel * 14.0;
        self.leaf_vel += accel * dt;
        self.leaf_angle += self.leaf_vel * dt;
    }

    pub fn draw(&self, p: &Painter, r: Rect, accent: Color, sleepy: bool, music_playing: bool) {
        let w = r.w;
        let h = r.h;
        let cx = r.x + w * 0.50;
        let cy = r.y + h * 0.58 + self.bob_y;

        // Map normalized [0..1] coords to box with squash-and-stretch around bottom-center pivot
        let rot_c = self.rot.cos();
        let rot_s = self.rot.sin();
        let map = |u: f32, v: f32| -> Vector2 {
            let lx = (u - 0.50) * w * self.sx;
            let ly = (v - 0.58) * h * self.sy;
            pt(cx + lx * rot_c - ly * rot_s, cy + lx * rot_s + ly * rot_c)
        };

        // Leaf secondary rotation around stem junction (0.615, 0.565)
        let lc = self.leaf_angle.cos();
        let ls = self.leaf_angle.sin();
        let map_leaf = |u: f32, v: f32| -> Vector2 {
            let du = u - 0.615;
            let dv = v - 0.565;
            let ru = 0.615 + du * lc - dv * ls;
            let rv = 0.565 + du * ls + dv * lc;
            map(ru, rv)
        };

        let stroke_w = (h * 0.145).clamp(1.7, 3.6);
        let vein_w = (h * 0.088).clamp(1.0, 2.2);

        // Warm 3D sculptural clay terracotta gradient (sunlit top -> deep rich base)
        let body_brush = self.make_terracotta_brush(p, r);

        // Soft diffused radial warmth aura (zero hard circle edge!) when delighted, hovering, or grooving
        let glow_strength = (self.hover_mix * 0.22)
            + if music_playing { 0.14 } else { 0.0 }
            + if matches!(self.mood, Mood::WinkHop | Mood::Giggle) { 0.20 } else { 0.0 };
        if glow_strength > 0.02 {
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: Color::rgba(242, 134, 72, glow_strength * 0.55).to_d2d() },
                D2D1_GRADIENT_STOP { position: 1.0, color: Color::rgba(242, 134, 72, 0.0).to_d2d() },
            ];
            unsafe {
                if let Ok(coll) = p.rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
                    let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                        center: pt(cx, cy + h * 0.05),
                        gradientOriginOffset: pt(0.0, 0.0),
                        radiusX: w * 0.56,
                        radiusY: h * 0.62,
                    };
                    if let Ok(gb) = p.rt.CreateRadialGradientBrush(&props, None, &coll) {
                        let el = D2D1_ELLIPSE { point: pt(cx, cy + h * 0.05), radiusX: w * 0.56, radiusY: h * 0.62 };
                        p.rt.FillEllipse(&el, &gb);
                    }
                }
            }
        }

        // 1. SMILE CURVE (exact original Arabic ت silhouette with dynamic grin/yawn curve)
        let smile_y_mid = 0.88 + self.smile_depth * 0.13;
        let smile_left_y = 0.39 - self.smile_depth * 0.05;
        let s0 = map(0.085, smile_left_y);
        let c1 = map(0.14, smile_y_mid + 0.06);
        let c2 = map(0.46, smile_y_mid + 0.04);
        let s1 = map(0.615, 0.565);

        unsafe {
            if let Ok(geom) = p.gfx.d2d.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(s0, D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: c1,
                        point2: c2,
                        point3: s1,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    if let Some(ref b) = body_brush {
                        p.rt.DrawGeometry(&geom, b, stroke_w, &p.gfx.round_stroke);
                    } else {
                        let b = p.brush(Color::rgb(208, 86, 42));
                        p.rt.DrawGeometry(&geom, &b, stroke_w, &p.gfx.round_stroke);
                    }
                    // Subtle glossy Pixar top rim highlight along inner smile edge
                    let hi_b = p.brush(Color::rgba(255, 224, 198, 0.34));
                    p.rt.DrawGeometry(&geom, &hi_b, stroke_w * 0.28, &p.gfx.round_stroke);
                }
            }
        }

        // 2. GRACEFUL LEAF on right end (with spring-physics secondary motion + inner vein)
        let lp0 = map_leaf(0.615, 0.565);
        let l_tip = map_leaf(0.955, 0.12);
        let l_bot1 = map_leaf(0.84, 0.65);
        let l_bot2 = map_leaf(0.94, 0.38);
        let l_top1 = map_leaf(0.76, 0.16);
        let l_top2 = map_leaf(0.585, 0.33);
        let v_end = map_leaf(0.835, 0.285);
        let v_ctrl = map_leaf(0.735, 0.43);

        unsafe {
            if let Ok(geom) = p.gfx.d2d.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(lp0, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: l_bot1,
                        point2: l_bot2,
                        point3: l_tip,
                    });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: l_top1,
                        point2: l_top2,
                        point3: lp0,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    // Warm translucent subsurface glow inside the leaf
                    let fill_b = p.brush(Color::rgba(232, 114, 62, 0.18));
                    p.rt.FillGeometry(&geom, &fill_b, None);
                    if let Some(ref b) = body_brush {
                        p.rt.DrawGeometry(&geom, b, stroke_w * 0.92, &p.gfx.round_stroke);
                    } else {
                        let b = p.brush(Color::rgb(208, 86, 42));
                        p.rt.DrawGeometry(&geom, &b, stroke_w * 0.92, &p.gfx.round_stroke);
                    }
                    let hi_b = p.brush(Color::rgba(255, 224, 198, 0.32));
                    p.rt.DrawGeometry(&geom, &hi_b, stroke_w * 0.24, &p.gfx.round_stroke);
                }
            }
            // Delicate inner leaf vein
            if let Ok(geom) = p.gfx.d2d.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(lp0, D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: v_ctrl,
                        point2: v_ctrl,
                        point3: v_end,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    if let Some(ref b) = body_brush {
                        p.rt.DrawGeometry(&geom, b, vein_w, &p.gfx.round_stroke);
                    }
                }
            }
        }

        // 3. TWO EXPRESSIVE 3D DOT EYES (independent cursor gaze + blink/wink/giggle/sleep)
        let gaze_u = self.look_x * 0.042;
        let gaze_v = self.look_y * 0.045;
        let eye_r = (h * 0.135).clamp(1.6, 3.8);
        self.draw_eye(p, map(0.32 + gaze_u, 0.38 + gaze_v), eye_r, self.left_open, sleepy && self.mood == Mood::Sleep, gaze_u, gaze_v);
        self.draw_eye(p, map(0.45 + gaze_u, 0.38 + gaze_v), eye_r, self.right_open, sleepy && self.mood == Mood::Sleep, gaze_u, gaze_v);

        // 4. SPARKLES (on WinkHop, Giggle, or MusicGroove!)
        if self.mood == Mood::WinkHop && (0.18..0.78).contains(&(self.mood_t / self.mood_dur.max(0.01))) {
            let qp = ((self.mood_t / self.mood_dur) - 0.18) / 0.60;
            let a = (qp * PI).sin();
            self.draw_sparkle(p, r.x + w * 0.96, r.y + h * 0.04 - a * 3.0, (h * 0.15) * a, Color::rgba(255, 228, 152, a));
            self.draw_sparkle(p, r.x + w * 0.08, r.y + h * 0.14 - a * 2.2, (h * 0.10) * a, accent.with_alpha(a * 0.95));
        } else if self.mood == Mood::Giggle {
            let qp = self.mood_t / self.mood_dur.max(0.01);
            let a = (qp * PI).sin();
            self.draw_sparkle(p, r.x + w * 0.93, r.y + h * 0.08 - a * 2.0, (h * 0.11) * a, Color::GOLD.with_alpha(a * 0.85));
        } else if music_playing {
            let pulse = (self.t * 6.45).sin().max(0.0);
            if pulse > 0.45 {
                let a = (pulse - 0.45) / 0.55;
                self.draw_sparkle(p, r.x + w * 0.94, r.y + h * 0.07 - a * 2.0, (h * 0.11) * a, Color::rgba(255, 228, 152, a * 0.9));
            }
        }

        // 5. SLEEPY FLOATING 'z' (tiny subtle cream glyph at night)
        if sleepy && self.mood == Mood::Sleep {
            let zt = (self.t * 0.55) % 1.0;
            let za = (zt * PI).sin() * 0.72;
            p.fill_circle(r.x + w * 0.93 + zt * 3.0, r.y + h * 0.22 - zt * 6.5, (h * 0.055).max(0.9), Color::rgba(255, 232, 200, za));
            p.fill_circle(r.x + w * 0.99 + zt * 4.2, r.y + h * 0.08 - zt * 7.5, (h * 0.04).max(0.7), Color::rgba(255, 232, 200, za * 0.7));
        }
    }

    fn make_terracotta_brush(&self, p: &Painter, r: Rect) -> Option<ID2D1LinearGradientBrush> {
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: Color::rgb(242, 128, 72).to_d2d() },
                D2D1_GRADIENT_STOP { position: 0.48, color: Color::rgb(212, 86, 42).to_d2d() },
                D2D1_GRADIENT_STOP { position: 1.0, color: Color::rgb(162, 54, 24).to_d2d() },
            ];
            let coll = p.rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).ok()?;
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: pt(r.x, r.y),
                endPoint: pt(r.x + r.w * 0.35, r.y + r.h),
            };
            p.rt.CreateLinearGradientBrush(&props, None, &coll).ok()
        }
    }

    fn draw_eye(&self, p: &Painter, pos: Vector2, rad: f32, open: f32, asleep: bool, gaze_u: f32, gaze_v: f32) {
        if open < -0.25 {
            // Happy Pixar wink / giggle arc (^ ^)
            let ew = rad * 1.15;
            let eh = rad * 0.65;
            unsafe {
                if let Ok(geom) = p.gfx.d2d.CreatePathGeometry() {
                    if let Ok(sink) = geom.Open() {
                        sink.BeginFigure(pt(pos.X - ew, pos.Y + eh * 0.4), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(pos.X - ew * 0.45, pos.Y - eh * 1.2),
                            point2: pt(pos.X + ew * 0.45, pos.Y - eh * 1.2),
                            point3: pt(pos.X + ew, pos.Y + eh * 0.4),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                        let b = p.brush(Color::rgb(232, 108, 56));
                        p.rt.DrawGeometry(&geom, &b, (rad * 0.65).max(1.2), &p.gfx.round_stroke);
                    }
                }
            }
            return;
        }
        if open <= 0.22 {
            // Peaceful sleeping arc (u) or blink line
            let ew = rad * 1.05;
            let curve = if asleep { rad * 0.65 } else { rad * 0.15 };
            unsafe {
                if let Ok(geom) = p.gfx.d2d.CreatePathGeometry() {
                    if let Ok(sink) = geom.Open() {
                        sink.BeginFigure(pt(pos.X - ew, pos.Y - curve * 0.2), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(pos.X - ew * 0.45, pos.Y + curve),
                            point2: pt(pos.X + ew * 0.45, pos.Y + curve),
                            point3: pt(pos.X + ew, pos.Y - curve * 0.2),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                        let b = p.brush(Color::rgb(206, 84, 42));
                        p.rt.DrawGeometry(&geom, &b, (rad * 0.58).max(1.1), &p.gfx.round_stroke);
                    }
                }
            }
            return;
        }
        // Sculpted 3D terracotta dot eye with glossy white Pixar catchlight!
        let ry = rad * open.clamp(0.25, 1.15);
        let rx = rad * (1.0 + (1.0 - open.min(1.0)) * 0.14);
        let el = D2D1_ELLIPSE {
            point: pos,
            radiusX: rx,
            radiusY: ry,
        };
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: Color::rgb(248, 138, 82).to_d2d() },
                D2D1_GRADIENT_STOP { position: 0.55, color: Color::rgb(210, 82, 40).to_d2d() },
                D2D1_GRADIENT_STOP { position: 1.0, color: Color::rgb(148, 48, 22).to_d2d() },
            ];
            if let Ok(coll) = p.rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
                let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                    center: pt(pos.X - rx * 0.28, pos.Y - ry * 0.30),
                    gradientOriginOffset: pt(0.0, 0.0),
                    radiusX: rx * 1.45,
                    radiusY: ry * 1.45,
                };
                if let Ok(brush) = p.rt.CreateRadialGradientBrush(&props, None, &coll) {
                    let b: ID2D1RadialGradientBrush = brush;
                    p.rt.FillEllipse(&el, &b);
                } else {
                    let b = p.brush(Color::rgb(210, 82, 40));
                    p.rt.FillEllipse(&el, &b);
                }
            }
        }
        // Tiny crisp white specular catchlight inside eye (shifts gently with gaze!)
        let cl_x = pos.X - rx * 0.30 + gaze_u * rx * 2.2;
        let cl_y = pos.Y - ry * 0.32 + gaze_v * ry * 2.0;
        p.fill_circle(cl_x, cl_y, (rad * 0.26).max(0.55), Color::rgba(255, 250, 240, 0.88));
    }

    fn draw_sparkle(&self, p: &Painter, cx: f32, cy: f32, s: f32, c: Color) {
        if s < 0.6 {
            return;
        }
        p.line(cx - s, cy, cx + s, cy, c, 1.15);
        p.line(cx, cy - s, cx, cy + s, c, 1.15);
        p.fill_circle(cx, cy, s * 0.28, c);
    }
}
