use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy_extended_ui::html::{HtmlClick, HtmlSource, HtmlSubmit};
use bevy_extended_ui::io::HtmlAsset;
use bevy_extended_ui::registry::UiRegistry;
use bevy_extended_ui::ExtendedUiPlugin;
use bevy_extended_ui_macros::html_fn;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Extended UI Test".to_string(),
                resolution: WindowResolution::new(800, 600),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(ExtendedUiPlugin)
        .add_systems(Startup, setup_ui)
        .run();
}

fn setup_ui(mut ui_registry: ResMut<UiRegistry>, asset_server: Res<AssetServer>) {
    info!("Loading UI from assets/ui/login.html");

   
    let handle: Handle<HtmlAsset> = asset_server.load("ui/login.html");
    ui_registry.add_and_use("login".to_string(), HtmlSource::from_handle(handle));

    info!("UI loaded successfully");
}

#[html_fn("on_close")]
fn on_close(In(event): In<HtmlClick>) {
    info!("Close button clicked! entity: {:?}", event.entity);
   
}

#[html_fn("on_login")]
fn on_login(In(event): In<HtmlSubmit>) {
    info!("Login form submitted! action: {:?}", event.action);

    let username = event.data.get("username").cloned().unwrap_or_default();
    let password = event.data.get("password").cloned().unwrap_or_default();

    info!("Login data => username='{}', password='{}'", username, password);
}

#[html_fn("on_register")]
fn on_register(In(event): In<HtmlClick>) {
    info!("Register link clicked! entity: {:?}", event.entity);
}

#[html_fn("on_forgot")]
fn on_forgot(In(event): In<HtmlClick>) {
    info!("Forgot password link clicked! entity: {:?}", event.entity);
}
