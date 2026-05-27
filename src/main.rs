use tokio::task::JoinError;

mod ui;

#[tokio::main]
async fn main() -> Result<(), JoinError> {
    println!("Hello, world!");
    let ui_handle = tokio::spawn(async move {
        let result = ui::render_ui().await;
        println!("{result:?}");
    });

    ui_handle.await

}
