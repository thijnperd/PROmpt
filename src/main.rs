#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use eframe::egui;
use prompt::app::{App, AppOptions};
use prompt::theme::StyleId;

fn print_help() {
    println!(
        "PROmpt {} - local-first prompt compiler\n\n\
         Usage: prompt [options]\n\n\
         Options:\n  \
           --style <neu|y2k|mcbling|aero>   Start in a style (default: last used)\n  \
           --view <forge|library|sources|settings>  Start on a view\n  \
           --size <WxH>                     Window size (default: 1440x920)\n  \
           --shot-dir <dir>                 QA mode: save screenshots of every style and view, then exit\n  \
           -h, --help                       Show this help\n  \
           -V, --version                    Show the version",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> eframe::Result<()> {
    let mut options = AppOptions {
        width: 1440.0,
        height: 920.0,
        ..Default::default()
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--shot-dir" => {
                if let Some(value) = args.get(i + 1) {
                    options.shot_dir = Some(PathBuf::from(value));
                    i += 1;
                }
            }
            "--size" => {
                if let Some(value) = args.get(i + 1) {
                    let parts: Vec<&str> = value.split(['x', 'X']).collect();
                    if parts.len() == 2 {
                        if let (Ok(w), Ok(h)) = (parts[0].parse::<f32>(), parts[1].parse::<f32>()) {
                            if w >= 800.0 && h >= 600.0 {
                                options.width = w;
                                options.height = h;
                            }
                        }
                    }
                    i += 1;
                }
            }
            "--style" => {
                if let Some(value) = args.get(i + 1) {
                    options.style = StyleId::from_key(&value.to_lowercase());
                    i += 1;
                }
            }
            "--view" => {
                if let Some(value) = args.get(i + 1) {
                    options.view = Some(value.to_lowercase());
                    i += 1;
                }
            }
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            "--version" | "-V" => {
                println!("PROmpt {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            other => {
                eprintln!("Unknown option: {other}");
            }
        }
        i += 1;
    }

    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([options.width, options.height])
        .with_min_inner_size([1040.0, 680.0])
        .with_title("PROmpt");
    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "PROmpt",
        native_options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, options)))),
    )
}
