mod urls;
mod world;


use reqwest::{Client, Error, Response};

use crate::urls::{AbsoluteUrl, ScarUrl};

async fn request(client: &Client, page: AbsoluteUrl) -> Result<Response, Error>{
    client.get(&*page).send().await
}

const ENTRYPOINT: &str = "xJpEAhDyoDMz4D8im9u8JrCTOL3Y0BJ1tQa_7Otjawc";

#[tokio::main]
async fn main() {
    let myclient = Client::new();
    let firstpage = ScarUrl::new("xJpEAhDyoDMz4D8im9u8JrCTOL3Y0BJ1tQa_7Otjawc".into());
    let response = request(&myclient, AbsoluteUrl::new(firstpage)).await;
    println!("Hello, world!");
    println!("{}",response.unwrap().text().await.unwrap());
}
