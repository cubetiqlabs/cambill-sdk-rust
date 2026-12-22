use cambill::{KhqrFormat, KhqrOptions, khqr_image_url, render_khqr};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn khqr_url_and_svg_render() {
    let url = khqr_image_url(
        "000201010212",
        Some(&KhqrOptions {
            format: KhqrFormat::Png,
            ..Default::default()
        }),
    )
    .expect("build KHQR URL");
    assert!(url.starts_with("https://cambill.cubis.tech/v1/khqr?"));
    assert!(url.contains("format=png"));

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/khqr"))
        .and(query_param("qr_string", "000201"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("Content-Type", "image/svg+xml")
                .set_body_string("<svg></svg>"),
        )
        .mount(&server)
        .await;

    let svg = render_khqr(
        "000201",
        Some(&KhqrOptions {
            base_url: Some(server.uri()),
            format: KhqrFormat::Svg,
            ..Default::default()
        }),
    )
    .await
    .expect("render KHQR SVG");
    assert_eq!(svg, b"<svg></svg>");
}
