use sablier_merkle_api::data_objects::response;
use vercel_runtime as Vercel;

fn main() -> Result<(), Vercel::Error> {
    tokio::runtime::Runtime::new()?.block_on(Vercel::run(Vercel::service_fn(handler)))
}

pub async fn handler(_req: Vercel::Request) -> Result<Vercel::Response<Vercel::ResponseBody>, Vercel::Error> {
    let body = std::env::vars().map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>().join("\n");

    response::to_vercel_message(200, body)
}
