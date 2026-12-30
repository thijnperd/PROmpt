//! Procedural OpenGL surfaces for the Y2K (liquid metal) and Frutiger Aero (wet glass) styles.
//! Both shaders are fully procedural: no textures, no image assets.

use eframe::egui;
use eframe::glow::{self, HasContext};
use egui_glow::CallbackFn;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShaderKind {
    Metal,
    Glass,
}

struct GlProgram {
    kind: ShaderKind,
    program: glow::Program,
    vao: glow::VertexArray,
    u_res: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_anim: Option<glow::UniformLocation>,
}

#[derive(Default)]
pub struct ShaderCache {
    programs: Mutex<Vec<GlProgram>>,
}

impl ShaderCache {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }
}

/// Queues a shader surface that fills `rect`.
pub fn paint(
    painter: &egui::Painter,
    cache: &Arc<ShaderCache>,
    rect: egui::Rect,
    kind: ShaderKind,
    time: f64,
    animate: bool,
) {
    if !rect.is_positive() {
        return;
    }
    let cache = cache.clone();
    let callback = CallbackFn::new(move |info, painter| {
        let gl = painter.gl();
        let mut guard = cache.programs.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !guard.iter().any(|prog| prog.kind == kind) {
            if let Some(prog) = create_program(gl, kind) {
                guard.push(prog);
            }
        }
        let Some(prog) = guard.iter().find(|prog| prog.kind == kind) else {
            return;
        };
        let viewport = info.viewport_in_pixels();
        let clip = info.clip_rect_in_pixels();
        unsafe {
            gl.use_program(Some(prog.program));
            gl.bind_vertex_array(Some(prog.vao));
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.uniform_2_f32(prog.u_res.as_ref(), viewport.width_px as f32, viewport.height_px as f32);
            gl.uniform_1_f32(prog.u_time.as_ref(), time as f32);
            gl.uniform_1_f32(prog.u_anim.as_ref(), if animate { 1.0 } else { 0.0 });
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(clip.left_px, clip.from_bottom_px, clip.width_px, clip.height_px);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.disable(glow::SCISSOR_TEST);
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.enable(glow::BLEND);
        }
    });
    painter.add(egui::PaintCallback {
        rect,
        callback: Arc::new(callback),
    });
}

fn create_program(gl: &glow::Context, kind: ShaderKind) -> Option<GlProgram> {
    let fragment = match kind {
        ShaderKind::Metal => METAL_FRAGMENT,
        ShaderKind::Glass => GLASS_FRAGMENT,
    };
    unsafe {
        let program = gl.create_program().ok()?;
        let vertex = gl.create_shader(glow::VERTEX_SHADER).ok()?;
        gl.shader_source(vertex, VERTEX);
        gl.compile_shader(vertex);
        if !gl.get_shader_compile_status(vertex) {
            eprintln!("PROmpt shader: vertex compile failed: {}", gl.get_shader_info_log(vertex));
            return None;
        }
        let frag = gl.create_shader(glow::FRAGMENT_SHADER).ok()?;
        gl.shader_source(frag, fragment);
        gl.compile_shader(frag);
        if !gl.get_shader_compile_status(frag) {
            eprintln!("PROmpt shader: fragment compile failed: {}", gl.get_shader_info_log(frag));
            return None;
        }
        gl.attach_shader(program, vertex);
        gl.attach_shader(program, frag);
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            eprintln!("PROmpt shader: link failed: {}", gl.get_program_info_log(program));
            return None;
        }
        gl.detach_shader(program, vertex);
        gl.detach_shader(program, frag);
        gl.delete_shader(vertex);
        gl.delete_shader(frag);
        let vao = gl.create_vertex_array().ok()?;
        let u_res = gl.get_uniform_location(program, "u_res");
        let u_time = gl.get_uniform_location(program, "u_time");
        let u_anim = gl.get_uniform_location(program, "u_anim");
        Some(GlProgram {
            kind,
            program,
            vao,
            u_res,
            u_time,
            u_anim,
        })
    }
}

const VERTEX: &str = r#"#version 330 core
out vec2 v_uv;
void main() {
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = p * 0.5;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
"#;

const METAL_FRAGMENT: &str = r#"#version 330 core
in vec2 v_uv;
out vec4 fragColor;
uniform vec2 u_res;
uniform float u_time;
uniform float u_anim;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}
float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 m = mat2(1.6, 1.2, -1.2, 1.6);
    for (int i = 0; i < 4; i++) {
        v += a * noise(p);
        p = m * p + vec2(1.7, 9.2);
        a *= 0.5;
    }
    return v;
}
float height(vec2 p, float t, out vec2 flow) {
    vec2 q = vec2(fbm(p * 1.9 + vec2(0.0, t * 0.11)), fbm(p * 1.9 + vec2(5.2, 1.3 - t * 0.09)));
    vec2 r = vec2(fbm(p * 2.3 + 2.6 * q + vec2(1.7, 9.2) + t * 0.13),
                  fbm(p * 2.3 + 2.6 * q + vec2(8.3, 2.8) - t * 0.10));
    flow = r;
    return fbm(p * 2.0 + 2.2 * r + q * 0.6);
}
void main() {
    float aspect = u_res.x / max(u_res.y, 1.0);
    vec2 p = (v_uv - 0.5) * vec2(aspect, 1.0) * 2.2;
    float t = u_time * u_anim;

    vec2 flow;
    float e = 0.015;
    float h = height(p, t, flow);
    vec2 f2;
    float hx = height(p + vec2(e, 0.0), t, f2) - h;
    float hy = height(p + vec2(0.0, e), t, f2) - h;
    vec3 n = normalize(vec3(-hx * 11.0, -hy * 11.0, 1.0));
    vec3 refl = reflect(vec3(0.0, 0.0, -1.0), n);

    // Procedural chrome environment: gunmetal, polished silver, white glint, ice blue.
    float band = refl.y * 1.35 + 0.5 + (flow.x - 0.5) * 0.85;
    vec3 col = mix(vec3(0.035, 0.055, 0.08), vec3(0.36, 0.43, 0.52), smoothstep(-0.05, 0.42, band));
    col = mix(col, vec3(0.92, 0.96, 1.0), smoothstep(0.46, 0.6, band));
    col = mix(col, vec3(0.13, 0.21, 0.3), smoothstep(0.66, 0.8, band));
    col = mix(col, vec3(0.72, 0.93, 1.0), smoothstep(0.86, 1.02, band));

    // Ice-blue and acid-green liquid ribbons.
    col += vec3(0.2, 0.66, 1.0) * pow(max(0.0, flow.y * 1.25 - 0.15), 3.0) * 0.28;
    col += vec3(0.55, 1.0, 0.22) * pow(max(0.0, flow.x * 1.35 - 0.5), 4.0) * 0.3;

    // Sharp specular glint.
    vec3 lightDir = normalize(vec3(0.35, 0.8, 0.45));
    float spec = pow(max(dot(refl, lightDir), 0.0), 36.0);
    col += vec3(1.0) * spec * 0.85;

    // Anodized brushed micro-streaks.
    float brushed = noise(vec2(v_uv.x * u_res.x * 0.045, v_uv.y * 46.0 + flow.y * 5.0)) - 0.5;
    col += brushed * 0.07;

    // Soft vignette so the widget text stays readable.
    float vig = smoothstep(1.25, 0.3, length((v_uv - 0.5) * vec2(1.0, 1.2)));
    col *= mix(0.66, 1.0, vig);

    fragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

const GLASS_FRAGMENT: &str = r#"#version 330 core
in vec2 v_uv;
out vec4 fragColor;
uniform vec2 u_res;
uniform float u_time;
uniform float u_anim;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}
float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 m = mat2(1.6, 1.2, -1.2, 1.6);
    for (int i = 0; i < 4; i++) {
        v += a * noise(p);
        p = m * p + vec2(1.7, 9.2);
        a *= 0.5;
    }
    return v;
}
void main() {
    float aspect = u_res.x / max(u_res.y, 1.0);
    vec2 p = (v_uv - 0.5) * vec2(aspect, 1.0) * 2.0;
    float t = u_time * u_anim;

    // Clean air and water: sky to aqua to sunlight.
    vec3 col = mix(vec3(0.06, 0.44, 0.74), vec3(0.34, 0.74, 0.93), smoothstep(0.0, 0.55, v_uv.y));
    col = mix(col, vec3(0.74, 0.95, 0.99), smoothstep(0.4, 1.0, v_uv.y));

    // Slow moving watercolor blobs.
    float b1 = fbm(p * 1.5 + vec2(t * 0.07, -t * 0.05));
    float b2 = fbm(p * 1.9 + vec2(-t * 0.06, t * 0.06) + 3.4 * b1);
    float b3 = fbm(p * 1.2 + vec2(t * 0.04, t * 0.03) + vec2(7.1, 2.9));
    col = mix(col, vec3(0.08, 0.62, 0.66), smoothstep(0.38, 0.86, b1) * 0.55);
    col = mix(col, vec3(0.36, 0.78, 0.2), smoothstep(0.46, 0.9, b2) * 0.52);
    col = mix(col, vec3(0.1, 0.7, 0.9), smoothstep(0.5, 0.92, b3) * 0.35);

    // Caustic light lines.
    float caust = pow(1.0 - abs(fbm(p * 2.6 + vec2(t * 0.05, -t * 0.03)) * 2.0 - 1.0), 7.0);
    col += vec3(0.75, 1.0, 1.0) * caust * 0.34;

    // Floating soap bubbles.
    for (int i = 0; i < 7; i++) {
        float fi = float(i);
        float speed = 0.02 + 0.03 * hash(vec2(fi, 4.4));
        vec2 c = vec2((hash(vec2(fi, 3.1)) - 0.5) * 2.3 + sin(t * 0.2 + fi * 1.7) * 0.25,
                      (hash(vec2(fi, 7.7)) * 1.8 + t * speed) - 1.1);
        c.x *= aspect * 0.72;
        float rad = 0.11 + 0.16 * hash(vec2(fi, 1.9));
        vec2 d = p - c;
        d.x /= aspect * 0.72;
        d.y *= 1.25;
        float l = length(d) / rad;
        float inside = smoothstep(1.0, 0.93, l);
        float rim = inside * smoothstep(0.72, 0.94, l);
        col += vec3(0.92, 1.0, 1.0) * rim * 0.42;
        float hi = smoothstep(0.26, 0.0, length(d / rad - vec2(-0.32, 0.34)));
        col += vec3(1.0) * hi * 0.55;
        float lo = smoothstep(0.2, 0.0, length(d / rad - vec2(0.34, -0.36)));
        col += vec3(0.2, 0.85, 0.8) * lo * 0.22;
        col *= mix(0.93, 1.0, 1.0 - inside * 0.6);
    }

    // Diagonal specular streaks across wet glass.
    float streak = smoothstep(0.82, 1.0, sin((v_uv.x * 1.2 + v_uv.y) * 3.4 + t * 0.18) * 0.5 + 0.5);
    col += vec3(1.0) * streak * 0.14;

    // Glossy top sheen.
    col += vec3(1.0) * smoothstep(0.5, 0.0, v_uv.y) * 0.16;

    fragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;
