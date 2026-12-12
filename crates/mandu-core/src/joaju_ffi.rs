//! Integração com as engines Joaju: renderização estática por crate
//! direta, PDF/Typst pela staticlib C-ABI pré-compilada.
//!
//! Regra da spec #59: estado vivo vai por crate; renderização estática
//! pode ir por FFI ou por crate quando a crate já está no grafo. As
//! seis engines de preview (chem, pedigree, lírica, wireframe,
//! sequence, graph) são Rust puro e já vêm na crate `joaju`, então
//! delegam direto para ela em todas as plataformas — é o que dá
//! paridade de preview ao Android (spec #60), onde a staticlib
//! compilada contra glibc não linka com a Bionic (spec 50).
//!
//! O PDF continua FFI: o motor Typst é pesado e vive na staticlib
//! `libjoaju` (spec 25); no Android ele segue desativado com erro
//! explícito, pela decisão de cliente móvel leve da spec 50.

#[cfg(not(target_os = "android"))]
use std::ffi::{CStr, CString};
#[cfg(not(target_os = "android"))]
use std::os::raw::c_char;
#[cfg(not(target_os = "android"))]
use std::ptr;

#[cfg(not(target_os = "android"))]
extern "C" {
    fn joaju_compile_markdown_to_pdf(
        markdown: *const c_char,
        out_pdf_data: *mut *mut u8,
        out_pdf_len: *mut usize,
        out_error: *mut *mut c_char,
    ) -> i32;

    fn joaju_compile_typst_to_pdf(
        typst_code: *const c_char,
        out_pdf_data: *mut *mut u8,
        out_pdf_len: *mut usize,
        out_error: *mut *mut c_char,
    ) -> i32;

    fn joaju_free_bytes(ptr: *mut u8, len: usize);
    fn joaju_free_string(ptr: *mut c_char);
}

/// Renders chemical SMILES or code block to SVG via the `joaju` crate.
pub fn render_chem(
    raw_code: &str,
    forced_format: Option<&str>,
) -> Result<(String, String), String> {
    joaju::render_chem(raw_code, forced_format)
}

/// Renders a clinical pedigree code block to SVG via the `joaju` crate.
pub fn render_pedigree(
    raw_code: &str,
    forced_format: Option<&str>,
) -> Result<(String, String), String> {
    joaju::render_pedigree(raw_code, forced_format)
}

/// Renders poetic scansion and poem DSL block to Typst markup.
pub fn render_lirica(code: &str) -> Result<String, String> {
    joaju::render_lirica(code)
}

/// Renders wireframe/salt UI mockup DSL block to Typst markup.
pub fn render_wireframe(code: &str) -> Result<String, String> {
    joaju::render_wireframe(code)
}

/// Renders sequence diagram DSL block to Typst markup.
pub fn render_sequence(code: &str) -> Result<String, String> {
    joaju::render_sequence(code)
}

/// Renders connected graph or flowchart DSL block to Typst markup.
pub fn render_graph(code: &str) -> Result<String, String> {
    joaju::render_graph(code)
}

/// Compiles Markdown text to PDF using the pre-compiled Typst/Joaju staticlib.
#[cfg(not(target_os = "android"))]
pub fn compile_markdown_to_pdf(markdown: &str, _template: Option<&str>) -> Result<Vec<u8>, String> {
    let c_md = CString::new(markdown).map_err(|e| format!("Invalid CString: {e}"))?;
    let mut out_data = ptr::null_mut();
    let mut out_len = 0;
    let mut out_error = ptr::null_mut();

    let rc = unsafe {
        joaju_compile_markdown_to_pdf(c_md.as_ptr(), &mut out_data, &mut out_len, &mut out_error)
    };

    if rc == 0 && !out_data.is_null() && out_len > 0 {
        let bytes = unsafe { std::slice::from_raw_parts(out_data, out_len).to_vec() };
        unsafe { joaju_free_bytes(out_data, out_len) };
        Ok(bytes)
    } else {
        let err_str = if !out_error.is_null() {
            let s = unsafe { CStr::from_ptr(out_error).to_string_lossy().into_owned() };
            unsafe { joaju_free_string(out_error) };
            s
        } else {
            "Unknown error in joaju_compile_markdown_to_pdf".to_string()
        };
        Err(err_str)
    }
}

/// Compiles Typst source text to PDF using the pre-compiled Typst/Joaju staticlib.
#[cfg(not(target_os = "android"))]
pub fn compile_typst_to_pdf(typst_code: &str) -> Result<Vec<u8>, String> {
    let c_code = CString::new(typst_code).map_err(|e| format!("Invalid CString: {e}"))?;
    let mut out_data = ptr::null_mut();
    let mut out_len = 0;
    let mut out_error = ptr::null_mut();

    let rc = unsafe {
        joaju_compile_typst_to_pdf(c_code.as_ptr(), &mut out_data, &mut out_len, &mut out_error)
    };

    if rc == 0 && !out_data.is_null() && out_len > 0 {
        let bytes = unsafe { std::slice::from_raw_parts(out_data, out_len).to_vec() };
        unsafe { joaju_free_bytes(out_data, out_len) };
        Ok(bytes)
    } else {
        let err_str = if !out_error.is_null() {
            let s = unsafe { CStr::from_ptr(out_error).to_string_lossy().into_owned() };
            unsafe { joaju_free_string(out_error) };
            s
        } else {
            "Unknown error in joaju_compile_typst_to_pdf".to_string()
        };
        Err(err_str)
    }
}

// -----------------------------------------------------------------------------
// Android: o preview roda pela crate (acima); só o PDF/Typst fica de fora,
// porque a staticlib glibc não linka com a Bionic e o motor Typst não cabe
// na decisão de cliente móvel leve (specs 50 e 60).
// -----------------------------------------------------------------------------

#[cfg(target_os = "android")]
pub fn compile_markdown_to_pdf(
    _markdown: &str,
    _template: Option<&str>,
) -> Result<Vec<u8>, String> {
    Err("PDF compilation via joaju C-ABI is unsupported on Android".to_string())
}

#[cfg(target_os = "android")]
pub fn compile_typst_to_pdf(_typst_code: &str) -> Result<Vec<u8>, String> {
    Err("PDF compilation via joaju C-ABI is unsupported on Android".to_string())
}
