//! Mürekkebin doğrudan OpenGL ile çizimi. Sayfadaki çizgiler ekran kartında durur; kaydırma ve yeni
//! çizgi çekme sırasında binlerce çizgi her karede yeniden kopyalanmaz.
use eframe::egui::Mesh;
use eframe::glow::{self, HasContext as _};
use std::sync::Mutex;

#[derive(Default)]
pub struct Buf {
    h: Option<(glow::VertexArray, glow::Buffer, glow::Buffer)>,
    n: i32,
    pub stale: bool,
}

/// Silinmeyi bekleyen tamponlar: GL çağrısı yalnızca çizim sırasında yapılabilir.
static TRASH: Mutex<Vec<(glow::VertexArray, glow::Buffer, glow::Buffer)>> = Mutex::new(vec![]);

impl Drop for Buf {
    fn drop(&mut self) {
        TRASH.lock().unwrap().extend(self.h.take());
    }
}

pub struct Gpu {
    hl: glow::Program,
    ink: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
}

const POS: &str = "vec2 p=(a*o.z+o.xy)/s; gl_Position=vec4(p.x*2.0-1.0,1.0-p.y*2.0,0.0,1.0);";

unsafe fn program(gl: &glow::Context, vs: &str, fs: &str) -> Option<glow::Program> {
    let prog = gl.create_program().ok()?;
    for (ty, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
        let sh = gl.create_shader(ty).ok()?;
        gl.shader_source(sh, src);
        gl.compile_shader(sh);
        if !gl.get_shader_compile_status(sh) {
            eprintln!("gölgelendirici: {}", gl.get_shader_info_log(sh));
            return None;
        }
        gl.attach_shader(prog, sh);
    }
    gl.link_program(prog);
    if !gl.get_program_link_status(prog) {
        eprintln!("gölgelendirici: {}", gl.get_program_info_log(prog));
        return None;
    }
    Some(prog)
}

unsafe fn bytes<T>(v: &[T]) -> &[u8] {
    std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v))
}

impl Gpu {
    pub fn new(gl: &glow::Context) -> Option<Self> {
        unsafe {
            let hl = program(
                gl,
                &format!("#version 330\nlayout(location=0) in vec2 a; uniform vec3 o; uniform vec2 s; void main(){{ {POS} }}"),
                "#version 330\nuniform vec3 c; out vec4 f; void main(){ f=vec4(c,1.0); }",
            )?;
            let ink = program(
                gl,
                &format!(
                    "#version 330\nlayout(location=0) in vec2 a; layout(location=1) in vec4 c; uniform vec3 o; uniform vec2 s; out vec4 v; void main(){{ {POS} v=c; }}"
                ),
                "#version 330\nin vec4 v; out vec4 f; void main(){ f=v; }",
            )?;
            Some(Self { hl, ink, vao: gl.create_vertex_array().ok()?, vbo: gl.create_buffer().ok()? })
        }
    }

    unsafe fn place(gl: &glow::Context, p: glow::Program, o: [f32; 3], s: [f32; 2]) {
        gl.use_program(Some(p));
        gl.uniform_3_f32_slice(gl.get_uniform_location(p, "o").as_ref(), &o);
        gl.uniform_2_f32_slice(gl.get_uniform_location(p, "s").as_ref(), &s);
    }

    /// Kalem çizgileri. `o`: kayma ve ölçek, `s`: görünüm boyutu.
    pub fn mesh(&self, gl: &glow::Context, m: &Mesh, b: &mut Buf, o: [f32; 3], s: [f32; 2]) {
        unsafe {
            for (a, v, e) in TRASH.lock().unwrap().drain(..) {
                gl.delete_vertex_array(a);
                gl.delete_buffer(v);
                gl.delete_buffer(e);
            }
            if b.h.is_none() {
                let (Ok(a), Ok(v), Ok(e)) = (gl.create_vertex_array(), gl.create_buffer(), gl.create_buffer()) else { return };
                b.h = Some((a, v, e));
                b.stale = true;
            }
            let (a, v, e) = b.h.unwrap();
            gl.bind_vertex_array(Some(a));
            if std::mem::take(&mut b.stale) {
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(v));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&m.vertices), glow::STATIC_DRAW);
                gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(e));
                gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(&m.indices), glow::STATIC_DRAW);
                // epaint::Vertex: konum (2 f32), uv (2 f32), renk (4 u8, önceden çarpılmış)
                let st = std::mem::size_of::<eframe::egui::epaint::Vertex>() as i32;
                gl.enable_vertex_attrib_array(0);
                gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, st, 0);
                gl.enable_vertex_attrib_array(1);
                gl.vertex_attrib_pointer_f32(1, 4, glow::UNSIGNED_BYTE, true, st, 16);
                b.n = m.indices.len() as i32;
            }
            Self::place(gl, self.ink, o, s);
            gl.draw_elements(glow::TRIANGLES, b.n, glow::UNSIGNED_INT, 0);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
    }

    /// MIN karışımı: alttaki siyah yazı siyah kalır, kendi üstünden geçince koyulaşmaz. Gece modunda MAX.
    pub fn highlighter(&self, gl: &glow::Context, tris: &[[f32; 2]], o: [f32; 3], s: [f32; 2], c: [f32; 3], night: bool) {
        unsafe {
            Self::place(gl, self.hl, o, s);
            gl.uniform_3_f32_slice(gl.get_uniform_location(self.hl, "c").as_ref(), &c);
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(tris), glow::STREAM_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
            gl.blend_equation_separate(if night { glow::MAX } else { glow::MIN }, glow::MAX);
            gl.draw_arrays(glow::TRIANGLES, 0, tris.len() as i32);
            gl.blend_equation(glow::FUNC_ADD);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
    }
}
