fn main() {
    laravel::tls::install_crypto_provider();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();

    let value = runtime.block_on(async { tokio::spawn(async { 37 }).await.unwrap() });
    assert_eq!(value, 37);
}
