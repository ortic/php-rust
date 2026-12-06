fn main() {
    // macOS: gd lives in a Homebrew keg, not the default library path.
    // Linux: libgd is in the system library path; no explicit search needed.
    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-search=native=/opt/homebrew/opt/gd/lib");
    }
    println!("cargo:rustc-link-lib=dylib=gd");
    // ext/xsl (src/xsltio.rs): the **system** libxslt/libexslt/libxml2 — the
    // same /usr/lib dylibs the PHP oracle links (they live in the dyld shared
    // cache; the linker resolves them through the SDK .tbd stubs).
    // ext/tidy (src/tidyio.rs): the **system** libtidy — the same Homebrew
    // keg the PHP oracle was configured against (--with-tidy=tidy-html5).
    // macOS: tidy lives in a Homebrew keg. Linux: system library path.
    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-search=native=/opt/homebrew/opt/tidy-html5/lib");
    }
    println!("cargo:rustc-link-lib=dylib=tidy");
    println!("cargo:rustc-link-lib=dylib=xslt");
    println!("cargo:rustc-link-lib=dylib=exslt");
    println!("cargo:rustc-link-lib=dylib=xml2");
    // libxml2 >= 2.12 renamed the XPath value-stack entry points `valuePop`/
    // `valuePush` to `xmlXPathValuePop`/`xmlXPathValuePush`, and the old names
    // are gone by 2.15 (PR #3: Arch, libxml2 2.15.4). The macOS system libxml2
    // is 2.9.13 and exports only the old names; Linux distributions ship both
    // eras (Debian/Ubuntu 2.9.x, Fedora/Arch >= 2.12), so the choice follows the
    // installed version, not the target OS. src/xsltio.rs picks the symbol
    // names with `cfg(libxml_xpath_new_names)`.
    println!("cargo:rustc-check-cfg=cfg(libxml_xpath_new_names)");
    println!("cargo:rerun-if-env-changed=PHPR_LIBXML_NEW_XPATH");
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");
    if libxml_uses_new_xpath_names() {
        println!("cargo:rustc-cfg=libxml_xpath_new_names");
    }
    // ext/intl (src/icuio.rs): the **system** ICU (libicuuc + libicui18n), the
    // library the oracle's intl links. ICU renames its C symbols per major
    // version (`unum_open_78`); the suffix is probed here.
    let (icu_version, icu_dir) = icu_probe();
    if let Some(dir) = icu_dir {
        println!("cargo:rustc-link-search=native={dir}");
    }
    let major = icu_version.split('.').next().unwrap_or("");
    let suffix = match std::env::var("PHPR_ICU_RENAMING").as_deref() {
        Ok("0") => String::new(),
        _ if major.is_empty() => String::new(),
        _ => format!("_{major}"),
    };
    println!("cargo:rustc-env=PHPR_ICU_SUFFIX={suffix}");
    println!("cargo:rustc-env=PHPR_ICU_VERSION={icu_version}");
    println!("cargo:rerun-if-env-changed=PHPR_ICU_VERSION");
    println!("cargo:rerun-if-env-changed=PHPR_ICU_RENAMING");
    let mut cpp = cc::Build::new();
    cpp.cpp(true).file("src/icu_msg.cpp").flag_if_supported("-std=c++17").warnings(false);
    if let Some(dir) = icu_dir_include() {
        cpp.include(dir);
    }
    cpp.compile("phpr_icu_msg");
    println!("cargo:rerun-if-changed=src/icu_msg.cpp");
    println!("cargo:rustc-link-lib=dylib=icui18n");
    println!("cargo:rustc-link-lib=dylib=icuuc");
    println!("cargo:rerun-if-changed=build.rs");
}

/// The installed ICU's full version ("78.2") and, on macOS, the keg's lib dir.
/// `PHPR_ICU_VERSION` overrides; then `pkg-config icu-uc`; macOS falls back to
/// the Homebrew `icu4c` keg's `libicuuc.<major>.dylib`.
fn icu_probe() -> (String, Option<String>) {
    let keg = if cfg!(target_os = "macos") {
        ["/opt/homebrew/opt/icu4c/lib", "/usr/local/opt/icu4c/lib"]
            .iter()
            .find(|d| std::path::Path::new(d).is_dir())
            .map(|d| d.to_string())
    } else {
        None
    };
    if let Ok(v) = std::env::var("PHPR_ICU_VERSION") {
        return (v, keg);
    }
    let mut cmd = std::process::Command::new("pkg-config");
    if let Some(k) = &keg {
        cmd.env("PKG_CONFIG_PATH", format!("{k}/pkgconfig"));
    }
    if let Ok(out) = cmd.args(["--modversion", "icu-uc"]).output() {
        if out.status.success() {
            return (String::from_utf8_lossy(&out.stdout).trim().to_string(), keg);
        }
    }
    (String::new(), keg)
}


/// `PHPR_LIBXML_NEW_XPATH=1|0` overrides the probe. Otherwise ask `pkg-config`,
/// then `xml2-config`, for the installed libxml2 version: new names from 2.12.
/// macOS never probes (system libxml2 2.9.x); an unknown version keeps the old
/// names, the pre-2.12 ABI that every libxml2 up to 2.14 still exports.
fn libxml_uses_new_xpath_names() -> bool {
    if let Ok(v) = std::env::var("PHPR_LIBXML_NEW_XPATH") {
        return v == "1";
    }
    if cfg!(target_os = "macos") {
        return false;
    }
    let probes: [(&str, &[&str]); 2] = [
        ("pkg-config", &["--modversion", "libxml-2.0"]),
        ("xml2-config", &["--version"]),
    ];
    for (cmd, args) in probes {
        let Ok(out) = std::process::Command::new(cmd).args(args).output() else { continue };
        if !out.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let mut parts = text.trim().split('.').map(|p| p.trim().parse::<u32>().unwrap_or(0));
        let (major, minor) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
        if major == 0 {
            continue;
        }
        return (major, minor) >= (2, 12);
    }
    false
}

/// The Homebrew icu4c keg's headers on macOS (Linux: the system include path).
fn icu_dir_include() -> Option<String> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    ["/opt/homebrew/opt/icu4c/include", "/usr/local/opt/icu4c/include"]
        .iter()
        .find(|d| std::path::Path::new(d).is_dir())
        .map(|d| d.to_string())
}
