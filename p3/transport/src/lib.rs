use wassel_sdk_p3::http::{Response, StatusCode, header};
use wassel_sdk_p3::{Request, read_text};

wit_bindgen::generate!({
    path: "../guest-wit",
    inline: "package wassel:transport; world transport { import wassel:guest/application@0.1.0; }",
    world: "transport",
    generate_all,
});
wassel_sdk_p3::export!(serve);

async fn serve(request: Request) -> Response<String> {
    let request = match read_text(request, 1024 * 1024).await {
        Ok(request) => request,
        Err(response) => return response,
    };
    let reply = wassel::guest::application::handle(
        request.method().as_str(),
        request.uri().path(),
        request.body(),
    );
    Response::builder()
        .status(reply.status)
        .header(header::CONTENT_TYPE, reply.content_type)
        .body(reply.body)
        .unwrap_or_else(|_| {
            let mut response = Response::new(String::new());
            *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
            response
        })
}
