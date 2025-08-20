use bevy::{prelude::*, window::WindowScaleFactorChanged};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Update, (read_event, read_value))
        .run();
}

fn read_event(mut ev: EventReader<WindowScaleFactorChanged>) {
    for ev in ev.read() {
        println!("WindowScaleFactorChanged Event: {:?}", ev);
    }
}

fn read_value(window: Single<&Window, Changed<Window>>, mut local_sf: Local<f32>) {
    if window.scale_factor() != *local_sf {
        *local_sf = window.scale_factor();
        println!("Window scale factor value changed: {}", *local_sf);
    }
}
