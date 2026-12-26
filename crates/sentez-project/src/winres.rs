// Shared by the binary build scripts: writes a Windows `.res` holding the application icon and
// hands it to the MSVC linker, so no resource compiler or extra crate is needed.

fn link_app_icon(root: &std::path::Path) {
    let table = root.join("data/brand/brand.toml");
    println!("cargo:rerun-if-changed={}", table.display());
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let brand: toml::Table = std::fs::read_to_string(&table).unwrap().parse().unwrap();
    let path = root.join(brand["files"]["app_icon"].as_str().unwrap());
    println!("cargo:rerun-if-changed={}", path.display());
    let ico = std::fs::read(&path).unwrap();
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("app.res");
    std::fs::write(&out, resource_file(&ico)).unwrap();
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn resource_file(ico: &[u8]) -> Vec<u8> {
    const RT_ICON: u16 = 3;
    const RT_GROUP_ICON: u16 = 14;
    let word = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
    let count = usize::from(u16::from_le_bytes([ico[4], ico[5]]));
    let mut res = Vec::new();
    push_resource(&mut res, 0, 0, &[]);
    let mut group = ico[..6].to_vec();
    for i in 0..count {
        let entry = &ico[6 + 16 * i..22 + 16 * i];
        let id = i as u16 + 1;
        let (len, offset) = (word(6 + 16 * i + 8), word(6 + 16 * i + 12));
        push_resource(&mut res, RT_ICON, id, &ico[offset..offset + len]);
        group.extend_from_slice(&entry[..12]);
        group.extend_from_slice(&id.to_le_bytes());
    }
    push_resource(&mut res, RT_GROUP_ICON, 1, &group);
    res
}

fn push_resource(res: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    const HEADER: u32 = 32;
    // Moveable, pure, discardable; US English. The empty leading record has neither.
    let (flags, language): (u16, u16) = if kind == 0 { (0, 0) } else { (0x1030, 0x0409) };
    res.extend_from_slice(&(data.len() as u32).to_le_bytes());
    res.extend_from_slice(&HEADER.to_le_bytes());
    for value in [0xFFFF, kind, 0xFFFF, name] {
        res.extend_from_slice(&value.to_le_bytes());
    }
    res.extend_from_slice(&0u32.to_le_bytes());
    res.extend_from_slice(&flags.to_le_bytes());
    res.extend_from_slice(&language.to_le_bytes());
    res.extend_from_slice(&[0; 8]);
    res.extend_from_slice(data);
    res.resize(res.len().next_multiple_of(4), 0);
}
