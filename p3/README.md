# Wassel SDK for WASI HTTP 0.3.0

The `p3` workspace builds independently of the Preview 2 SDK. Add
`wassel-sdk-p3` as a path dependency of a `cdylib`. Use `export!` once
in the library:

```rust
use wassel_sdk_p3::{Request, http::Response};

async fn hello(request: Request) -> Response<String> {
    Response::new(format!("Hello from {}", request.uri().path()))
}

wassel_sdk_p3::export!(hello);
```

`Request` carries a streaming body. For small UTF-8 payloads,
`read_text(request, max_bytes).await` returns a buffered request or an HTTP
error response (400 for malformed input, 413 for a size violation). Enable the
`sql` feature for `sql::query(statement, params)`, a synchronous import of
`wassel:database/sql@0.1.0`. PostgreSQL parameters are separate strings and
rows contain nullable strings in column order.

## Transport for other languages

Generate bindings for the `guest` world from the [guest-wit](guest-wit)
directory, including its `deps` subdirectory. Build your application as a
WebAssembly component exporting `wassel:guest/application@0.1.0`.
The `wassel-transport` component imports that interface. It passes the
method, path without query, and UTF-8 body (up to 1 MiB) to the application.
The application returns a status, content type and UTF-8 body. Only the
transport handles the async WASI HTTP streams. The application can have its
own host imports, including SQL.

With Rust, Bash, `flock`, and `wasm-tools` 1.264.0 on `PATH`, run:

```sh
rustup target add wasm32-unknown-unknown
path/to/sdk-rust/p3/link.sh application.wasm service.wasm
wasm-tools component wit service.wasm
```

The script builds the transport, composes it with the supplied component,
and validates the result before replacing the output. It accepts paths
relative to the caller's working directory. Parallel invocations can share
the default `p3/target` directory or an explicit `CARGO_TARGET_DIR`.

The final component exports `wasi:http/handler@0.3.0`. The host must drive
the component's async tasks while reading its response body.
