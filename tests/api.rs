use barcode::{Dns1d, Dns2d, Options1d, Options2d, Rgb};

#[test]
fn dns1d_svg_contains_bars_and_escapes() {
    let d = Dns1d::new();
    let svg = d
        .get_barcode_svg(
            "ABC123",
            "C128",
            Options1d {
                show_code: true,
                inline: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<rect"));
    assert!(svg.contains(">ABC123</text>"));

    let payload = "<script>document.title='XSS'</script>";
    let svg = d
        .get_barcode_svg(
            payload,
            "C128",
            Options1d {
                show_code: true,
                inline: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(!svg.contains("<script>"));
    assert!(svg.contains("&lt;script&gt;"));
}

#[test]
fn dns1d_html_escapes() {
    let html = Dns1d::new()
        .get_barcode_html(
            "<b>&",
            "C128",
            Options1d {
                show_code: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(!html.contains("<b>"));
    assert!(html.contains("&lt;b&gt;&amp;"));
}

#[test]
fn dns1d_png() {
    let png = Dns1d::new()
        .get_barcode_png(
            "5901234123457",
            "EAN13",
            Options1d {
                bar_width: 2,
                height: 60,
                background: Some(Rgb::WHITE),
                ..Default::default()
            },
        )
        .unwrap();
    assert!(png.len() > 50);
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn dns2d_qr() {
    let d = Dns2d::new();
    let svg = d
        .get_barcode_svg(
            "https://milon.im",
            "QRCODE",
            Options2d {
                module: 4,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(svg.contains("<rect"));

    let png = d
        .get_barcode_png(
            "hello",
            "QRCODE",
            Options2d {
                module: 4,
                background: Some(Rgb::WHITE),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn dns2d_datamatrix() {
    let svg = Dns2d::new()
        .get_barcode_svg(
            "DM-TEST",
            "DATAMATRIX",
            Options2d {
                module: 4,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(svg.contains("<rect"));
}

#[test]
fn unsupported_type() {
    let err = Dns1d::new()
        .get_barcode_svg("x", "NOPE", Options1d::default())
        .unwrap_err();
    assert!(err.to_string().contains("unsupported"));
}
