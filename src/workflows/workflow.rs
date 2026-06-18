// Orchestriert den gesamten Render-Loop: pro Frame wird der Diamant rotiert,
// projiziert, beleuchtet, einfarbig nach Regenbogen-Hue gefaerbt (15-Bit-Quantisierung),
// und schliesslich ins Terminal gezeichnet. Diese Datei enthaelt bewusst keine
// mathematischen Details selbst, sondern ruft nur die einzelnen Flows in der richtigen
// Reihenfolge auf (Orchestrierungsebene, analog zu workflow::run() in den anderen Projekten).
//

use crate::flows::color_changing::calculate_brightness;
use crate::flows::color_changing::hue_to_rgb;
use crate::flows::color_changing::quantize_to_palette;
use crate::flows::diamond_operations::build_diamond;
use crate::flows::framebuffer_operations::clear_buffer;
use crate::flows::framebuffer_operations::create_framebuffer;
use crate::flows::framebuffer_operations::plot_if_closer;
use crate::flows::rendering::calculate_facet_normal;
use crate::flows::rendering::project_point;
use crate::flows::rendering::rasterize_triangle;
use crate::flows::rendering::render_frame_to_terminal;
use crate::flows::rendering::rotate_point;
use crate::flows::rendering::select_brightness_character;
use crate::models::brightness_scale::BrightnessScale;
use crate::models::diamond::{DiamondProportion, DiamondShape};
use crate::models::framebuffer::Framebuffer;
use crate::models::geometry::{Facet, ScreenTriangle, Vector};
use crate::models::render_settings::ProjectionSettings;
use crate::models::rotation_angle::RotationAngle;

use std::io::{self, Write, stdout};
use std::panic;
use std::thread::sleep;
use std::time::Duration;

pub fn run() {
    let screen_width: usize = 100;
    let screen_height: usize = 45;
    let frame_delay = Duration::from_millis(33);

    let rotation_speed_x: f64 = 0.018;
    let rotation_speed_y: f64 = 0.029;
    let hue_shift_per_frame: f64 = 1.4;

    let diamond: DiamondShape = build_diamond::run(&DiamondProportion::standard_brilliant());
    let projection_settings = ProjectionSettings {
        viewer_distance: 4.0,
        screen_width: screen_width as f64,
        screen_height: screen_height as f64,
        horizontal_scale: 55.0,
        vertical_scale: 27.0,
    };
    let brightness_scale = BrightnessScale::standard();
    let light_direction = Vector::new(0.4, 0.6, -1.0);

    let mut framebuffer: Framebuffer = create_framebuffer::run(screen_width, screen_height);
    let mut angle_x = 0.0_f64;
    let mut angle_y = 0.0_f64;
    let mut hue_degrees = 0.0_f64;

    setup_terminal();

    loop {
        clear_buffer::run(&mut framebuffer);

        let rotation = RotationAngle {
            around_x_axis: angle_x,
            around_y_axis: angle_y,
        };
        let facet_color = quantize_to_palette::run(hue_to_rgb::run(hue_degrees));
        let palette = [facet_color];

        render_diamond_frame(
            &diamond,
            rotation,
            &projection_settings,
            light_direction,
            &brightness_scale,
            &mut framebuffer,
        );
        render_frame_to_terminal::run(&framebuffer, &palette, &mut stdout());

        angle_x += rotation_speed_x;
        angle_y += rotation_speed_y;
        hue_degrees += hue_shift_per_frame;

        sleep(frame_delay);
    }
}

// Bereitet das Terminal fuer den Render-Loop vor: leert den Bildschirm einmalig,
// versteckt den Cursor und registriert Wiederherstellungs-Handler fuer CTRL+C
// und Panics. Wird einmal zu Beginn von run() aufgerufen.
fn setup_terminal() {
    print!("\x1b[2J");
    hide_cursor();
    restore_cursor_on_exit();
}

// Versteckt den Terminal-Cursor fuer die Dauer des Render-Loops.
fn hide_cursor() {
    print!("\x1B[?25l");
    io::stdout().flush().unwrap();
}

// Stellt den Cursor wieder her, wenn der Prozess durch einen Panic beendet wird.
// Der originale Panic-Hook bleibt erhalten und wird danach ausgefuehrt.
fn restore_cursor_on_exit() {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        print!("\x1B[?25h");
        io::stdout().flush().ok();
        default_hook(info);
    }));

    // CTRL+C (SIGINT): Cursor wiederherstellen, dann sauber beenden.
    ctrlc::set_handler(|| {
        print!("\x1B[?25h");
        io::stdout().flush().ok();
        std::process::exit(0);
    })
    .unwrap();
}

fn render_diamond_frame(
    diamond: &DiamondShape,
    rotation: RotationAngle,
    projection_settings: &ProjectionSettings,
    light_direction: Vector,
    brightness_scale: &BrightnessScale,
    framebuffer: &mut Framebuffer,
) {
    for facet in &diamond.facets {
        let rotated_a = rotate_point::run(
            facet.vertex_a,
            RotationAngle {
                around_x_axis: rotation.around_x_axis,
                around_y_axis: rotation.around_y_axis,
            },
        );
        let rotated_b = rotate_point::run(
            facet.vertex_b,
            RotationAngle {
                around_x_axis: rotation.around_x_axis,
                around_y_axis: rotation.around_y_axis,
            },
        );
        let rotated_c = rotate_point::run(
            facet.vertex_c,
            RotationAngle {
                around_x_axis: rotation.around_x_axis,
                around_y_axis: rotation.around_y_axis,
            },
        );

        let rotated_facet = Facet::new(rotated_a, rotated_b, rotated_c);
        let surface_normal = calculate_facet_normal::run(rotated_facet);

        // Backface Culling: Facetten, die vom Betrachter abgewandt sind, werden nicht
        // gezeichnet. Das spart Rechenzeit und verhindert, dass die Rueckseite durchscheint.
        if surface_normal.z_coordinate >= 0.0 {
            continue;
        }

        let brightness = calculate_brightness::run(surface_normal, light_direction);
        let character = select_brightness_character::run(brightness_scale, brightness);

        let screen_a = project_point::run(rotated_a, projection_settings);
        let screen_b = project_point::run(rotated_b, projection_settings);
        let screen_c = project_point::run(rotated_c, projection_settings);

        let triangle = ScreenTriangle::new(screen_a, screen_b, screen_c);
        let rasterized_pixels =
            rasterize_triangle::run(framebuffer.width, framebuffer.height, triangle);

        for pixel in rasterized_pixels {
            plot_if_closer::run(
                framebuffer,
                pixel.x_coordinate,
                pixel.y_coordinate,
                pixel.depth,
                character,
                0,
            );
        }
    }
}
