use std::process::Command;

#[test]
fn file_bindings_and_output_order() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a");
    let b = dir.path().join("b");
    std::fs::write(&a, "price\tid\n100\t7\n").unwrap();
    std::fs::write(&b, "id\tprice\n8\t110\n").unwrap();
    for (mode, expr, expected) in [
        ("eval", "@price", "price\n100\n110\n"),
        ("eval", "@1", "price\n100\n8\n"),
        ("eval", "@price * 2 as @price; @price", "price\n200\n220\n"),
        ("eval", "10 / 3 * 3", "10 / 3 * 3\n10\n10\n"),
        ("filter", "@price > 105", "price\tid\n110\t8\n"),
        (
            "extend",
            "@price * 2 as @total",
            "price\tid\ttotal\n100\t7\t200\n110\t8\t220\n",
        ),
        (
            "mutate",
            "@price * 2 as @price",
            "price\tid\n200\t7\n220\t8\n",
        ),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_tva"))
            .args(["expr", "-H", "-m", mode, "-E", expr])
            .arg(&a)
            .arg(&b)
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out);
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            expected,
            "{mode} {expr}"
        );
    }
}
