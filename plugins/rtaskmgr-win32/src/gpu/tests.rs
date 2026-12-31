use super::*;

fn key(name: &str, address: Option<(u32, u32, u32)>) -> AdapterKey {
    AdapterKey { name: name.into(), dedicated: 4 << 30, shared: 8 << 30, address }
}

#[test]
fn one_card_under_several_ids_stays_one_and_twins_stay_two() {
    // #59: one physical GPU listed under several adapter IDs: the same PCI address
    assert!(key("Intel Arc B580", Some((3, 0, 0))).same(&key("Intel Arc B580", Some((3, 0, 0)))));
    // #1152: two identical cards: same name and memory, different addresses
    assert!(!key("Intel Arc B580", Some((3, 0, 0))).same(&key("Intel Arc B580", Some((4, 0, 0)))));
    // no address reported: fall back to name and memory, as before
    assert!(key("NVIDIA GeForce RTX 4090", None).same(&key("NVIDIA GeForce RTX 4090", None)));
    assert!(!key("NVIDIA GeForce RTX 4090", None).same(&key("NVIDIA GeForce RTX 4080", None)));
    // one side without an address: the name decides, never a crash or a false merge of different cards
    assert!(key("Intel Arc B580", Some((3, 0, 0))).same(&key("Intel Arc B580", None)));
    assert!(!key("Intel Arc B580", Some((3, 0, 0))).same(&key("Intel Arc A770", None)));
    // #4138: the sentinel address is no address, so the name and memory decide
    assert!(key("Intel(R) Iris(R) Xe Graphics", Some((0, 2, 0))).same(&key("Intel(R) Iris(R) Xe Graphics", Some(SENTINEL_ADDRESS))));
    assert!(!key("Intel(R) Iris(R) Xe Graphics", Some((0, 2, 0))).same(&key("NVIDIA GeForce RTX 3060 Laptop GPU", Some(SENTINEL_ADDRESS))));
}

#[test]
fn sentinel_duplicate_drops_and_the_physical_card_wins_in_either_order() {
    assert_eq!(valid_address(Some(SENTINEL_ADDRESS)), None);
    assert_eq!(valid_address(Some((0, 2, 0))), Some((0, 2, 0)));
    assert_eq!(valid_address(None), None);
    const NAME: &str = "Intel(R) Iris(R) Xe Graphics";
    let real = key(NAME, Some((0, 2, 0)));
    let phantom = key(NAME, Some(SENTINEL_ADDRESS));
    // #4138 as reported: the physical card first, the sentinel duplicate second
    assert_eq!(dedup(&[real.clone(), phantom.clone()]), vec![0]);
    // mirrored: the sentinel enumerated first must not keep the phantom LUID
    assert_eq!(dedup(&[phantom.clone(), real.clone()]), vec![1]);
    // a standalone sentinel adapter stays: there is no physical card to take its place
    assert_eq!(dedup(std::slice::from_ref(&phantom)), vec![0]);
    // no address reported at all (the D3DKMT query failed): the same branches as the sentinel
    let unaddressed = key(NAME, None);
    assert_eq!(dedup(&[unaddressed.clone(), real.clone()]), vec![1]);
    assert_eq!(dedup(&[real.clone(), unaddressed.clone()]), vec![0]);
    assert_eq!(dedup(std::slice::from_ref(&unaddressed)), vec![0]);
    // same name but different memory: not this card's phantom, in either order
    let mut other_memory = key(NAME, Some((0, 2, 0)));
    other_memory.dedicated = 256 << 20;
    assert_eq!(dedup(&[phantom.clone(), other_memory.clone()]), vec![0, 1]);
    assert_eq!(dedup(&[other_memory.clone(), phantom.clone()]), vec![0, 1]);
    // #1152 through dedup: identical twins at distinct valid addresses both stay
    assert_eq!(dedup(&[key(NAME, Some((0, 2, 0))), key(NAME, Some((0, 3, 0)))]), vec![0, 1]);
    // #59 through dedup: one card under several IDs at one address stays one
    assert_eq!(dedup(&[key(NAME, Some((0, 2, 0))), key(NAME, Some((0, 2, 0)))]), vec![0]);
}

#[test]
fn real_adapters_have_names_and_directx() {
    if std::env::var_os("CI").is_some() {
        return; // GitHub's VMs have no GPU (DXGI lists no adapter)
    }
    let a = adapters();
    assert!(!a.is_empty(), "DXGI должен вернуть хотя бы один адаптер");
    for g in &a {
        eprintln!("{g:?} temp={:?}", temperature(g.luid));
        assert!(!g.name.is_empty() && g.dx.starts_with("DirectX"), "{g:?}");
    }
}
