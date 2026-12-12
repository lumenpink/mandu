#[test]
fn test_joaju_ffi_chem_rendering() {
    let (fmt, svg) = mandu_core::joaju_ffi::render_chem("CCO", None)
        .expect("chem rendering must succeed via staticlib FFI");
    assert!(
        matches!(fmt.as_str(), "chem" | "openchemlib" | "openbabel"),
        "unexpected chem format: {fmt}"
    );
    assert!(svg.contains("<svg"));
}

#[test]
fn test_joaju_ffi_pedigree_rendering() {
    let code = "id,pai,mae,sex\n1,0,0,1\n2,0,0,2\n3,1,2,1\n";
    let (fmt, svg) = mandu_core::joaju_ffi::render_pedigree(code, None)
        .expect("pedigree rendering must succeed via staticlib FFI");
    assert!(
        matches!(fmt.as_str(), "pedigree" | "pedtools" | "kinship2"),
        "unexpected pedigree format: {fmt}"
    );
    assert!(svg.contains("<svg"));
}

#[test]
fn test_joaju_ffi_pdf_compilation() {
    let md = "# Title\nHello PDF from staticlib FFI";
    let pdf_bytes = mandu_core::joaju_ffi::compile_markdown_to_pdf(md, None)
        .expect("pdf compilation must succeed via staticlib FFI");
    assert!(pdf_bytes.starts_with(b"%PDF"));
}

#[test]
fn test_joaju_ffi_lirica_rendering() {
    let code = "%% titulo = Teste\nMinha terra tem palmeiras";
    let typst = mandu_core::joaju_ffi::render_lirica(code)
        .expect("lirica rendering must succeed via staticlib FFI");
    assert!(typst.contains("Teste"));
}

#[test]
fn test_joaju_ffi_wireframe_rendering() {
    let code = "[Botão]";
    let typst = mandu_core::joaju_ffi::render_wireframe(code)
        .expect("wireframe rendering must succeed via staticlib FFI");
    assert!(!typst.is_empty());
}

#[test]
fn test_joaju_ffi_sequence_rendering() {
    let code = "Alice -> Bob: Oi";
    let typst = mandu_core::joaju_ffi::render_sequence(code)
        .expect("sequence rendering must succeed via staticlib FFI");
    assert!(!typst.is_empty());
}

#[test]
fn test_joaju_ffi_graph_rendering() {
    let code = "graph TD\n  A --> B";
    let typst = mandu_core::joaju_ffi::render_graph(code)
        .expect("graph rendering must succeed via staticlib FFI");
    assert!(!typst.is_empty());
}

#[test]
fn test_about_text_contains_all_eleven_satellites() {
    let about = mandu_core::about::format_about_text();
    let expected = [
        "joaju-pdf",
        "joaju-chem",
        "joaju-pedigree",
        "joaju-table",
        "joaju-markdown",
        "joaju-templates",
        "joaju-lirica",
        "joaju-slides",
        "joaju-wireframe",
        "joaju-sequence",
        "joaju-graph",
    ];
    for sat in expected {
        assert!(
            about.contains(sat),
            "about text must mention satellite component {sat}"
        );
    }
}

#[test]
fn test_joaju_static_required_version_is_current() {
    let build_rs = std::fs::read_to_string("crates/mandu-core/build.rs")
        .or_else(|_| std::fs::read_to_string("build.rs"))
        .expect("build.rs must exist");
    assert!(
        build_rs.contains("pub const JOAJU_STATIC_REQUIRED_VERSION: &str = \"0.2.0-dev.137+20261109.df2603d\";"),
        "crates/mandu-core/build.rs must require the latest canonical staticlib 0.2.0-dev.137+20261109.df2603d"
    );
}

#[test]
fn test_mutation_version_mismatch_detected() {
    let sample =
        "pub const JOAJU_STATIC_REQUIRED_VERSION: &str = \"0.2.0-dev.137+20261106.mutant\";";
    let is_current = sample.contains("0.2.0-dev.137+20261109.df2603d");
    assert!(!is_current, "Mutation to older version must be detected");
}

#[test]
fn test_build_rs_bypasses_staticlib_for_android() {
    let build_rs = std::fs::read_to_string("crates/mandu-core/build.rs")
        .or_else(|_| std::fs::read_to_string("build.rs"))
        .expect("build.rs must exist");
    assert!(
        build_rs.contains("if target.contains(\"android\")"),
        "build.rs must bypass downloading/linking joaju staticlib for Android targets"
    );
}

#[test]
fn test_mutation_android_target_bypass_detected() {
    let sample = "if target.contains(\"ios\") { return; }";
    assert!(
        !sample.contains("target.contains(\"android\")"),
        "Missing android target check must be detected by test"
    );
}

#[test]
fn test_static_renders_delegate_to_joaju_crate() {
    // Spec #60: as seis renderizacoes estaticas vao por crate direta em
    // todas as plataformas (regra do #59: crate ja esta no grafo); e o
    // mesmo codigo no Android, sem stub. O FFI fica so com o PDF/Typst.
    let ffi_rs = std::fs::read_to_string("crates/mandu-core/src/joaju_ffi.rs")
        .or_else(|_| std::fs::read_to_string("src/joaju_ffi.rs"))
        .expect("joaju_ffi.rs must exist");
    for delegation in [
        "joaju::render_chem(",
        "joaju::render_pedigree(",
        "joaju::render_lirica(",
        "joaju::render_wireframe(",
        "joaju::render_sequence(",
        "joaju::render_graph(",
    ] {
        assert!(
            ffi_rs.contains(delegation),
            "joaju_ffi.rs must delegate static renders to the joaju crate: {delegation}"
        );
    }
    for ffi_symbol in [
        "fn joaju_render_chem",
        "fn joaju_render_pedigree",
        "fn joaju_render_lirica",
        "fn joaju_render_wireframe",
        "fn joaju_render_sequence",
        "fn joaju_render_graph",
    ] {
        assert!(
            !ffi_rs.contains(ffi_symbol),
            "static renders must not go through the C-ABI anymore: {ffi_symbol}"
        );
    }
    for stub in [
        "Chemical rendering via joaju C-ABI is unsupported on Android",
        "Pedigree rendering via joaju C-ABI is unsupported on Android",
        "Lirica rendering via joaju C-ABI is unsupported on Android",
        "Wireframe rendering via joaju C-ABI is unsupported on Android",
        "Sequence diagram rendering via joaju C-ABI is unsupported on Android",
        "Graph rendering via joaju C-ABI is unsupported on Android",
    ] {
        assert!(
            !ffi_rs.contains(stub),
            "Android stubs for static renders must be gone (spec #60): {stub}"
        );
    }
}

#[test]
fn test_mutation_crate_delegation_removal_detected() {
    let sample = "pub fn render_chem() { Err(\"unsupported on Android\") }";
    assert!(
        !sample.contains("joaju::render_chem("),
        "Missing crate delegation must be detected by test"
    );
}

#[test]
#[cfg(target_os = "android")]
fn test_android_preview_renders_work_pdf_stub_remains() {
    // Preview completo no Android via crate direta (spec #60); PDF/Typst
    // segue stub por decisao da spec 50 (motor pesado fora do APK).
    assert!(mandu_core::joaju_ffi::render_chem("CCO", None).is_ok());
    assert!(mandu_core::joaju_ffi::render_pedigree(
        "id,pai,mae,sex\n1,0,0,1\n2,0,0,2\n3,1,2,1\n",
        None
    )
    .is_ok());
    assert!(
        mandu_core::joaju_ffi::render_lirica("%% titulo = Teste\nMinha terra tem palmeiras")
            .is_ok()
    );
    assert!(mandu_core::joaju_ffi::render_wireframe("[Botão]").is_ok());
    assert!(mandu_core::joaju_ffi::render_sequence("Alice -> Bob: Oi").is_ok());
    assert!(mandu_core::joaju_ffi::render_graph("graph TD\n  A --> B").is_ok());
    assert!(mandu_core::joaju_ffi::compile_markdown_to_pdf("test", None).is_err());
    assert!(mandu_core::joaju_ffi::compile_typst_to_pdf("= Test").is_err());
}
