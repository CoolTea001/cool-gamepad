//! The Xbox controller diagram. The artwork is the same traced SVG the Vue
//! component used; Rune draws it as an image and overlays hit targets (and the
//! moving stick caps) as elements so the Test page can drive the virtual pad.

use super::labels::*;
use super::theme::{self, Palette};
use super::Cool;
use crate::state::Snapshot;
use cool_gamepad_core::input::{BTN_LEFT_THUMB, BTN_RIGHT_THUMB};
use cool_gamepad_core::sim::{SimStick, SimTrigger};
use rune::{el, text, Color, Drag, El, Phase, Tx};

const VIEW_W: f32 = 1900.0;
const VIEW_H: f32 = 1290.0;

fn vx(v: f32, scale: f32) -> f32 {
    (v + 100.0) * scale
}

fn vy(v: f32, scale: f32) -> f32 {
    (v + 41.0) * scale
}

/// The controller at `width` points. `interactive` attaches press/drag
/// handlers; callers only set it when the simulator is connected.
pub fn diagram(state: &Cool, snap: &Snapshot, p: &Palette, interactive: bool, width: f32) -> El {
    let s = width / VIEW_W;
    let height = VIEW_H * s;
    let connected = snap.pad.connected;
    let buttons = snap.pad.buttons;
    let active = |bit: u16| connected && buttons & bit != 0;

    let mut stack = el().size(width, height);
    if let Some(image) = &state.controller_svg {
        stack = stack.child(
            el().absolute(0.0, 0.0)
                .size(width, height)
                .pixels_fit(image.pixels(), rune::SurfaceFit::Fit),
        );
    } else {
        stack = stack.child(
            el().absolute(0.0, 0.0)
                .size(width, height)
                .center()
                .fill(p.card)
                .child(text("手柄").font(theme::H2).color(p.text_muted)),
        );
    }

    // Triggers: small caps behind the shell.
    let trig_w = 86.0 * s;
    let trig_h = 56.0 * s;
    let mut left_trig = trigger_hit(
        vx(385.0, s),
        vy(100.0, s),
        trig_w,
        trig_h,
        snap.pad.lt,
        connected,
        p,
    );
    let mut right_trig = trigger_hit(
        vx(1226.0, s),
        vy(100.0, s),
        trig_w,
        trig_h,
        snap.pad.rt,
        connected,
        p,
    );
    if interactive {
        left_trig = left_trig.on_drag(trigger_handler(SimTrigger::Lt));
        right_trig = right_trig.on_drag(trigger_handler(SimTrigger::Rt));
    }
    stack = stack.child(left_trig).child(right_trig);

    // Shoulders (LB / RB).
    let shoulder_w = 300.0 * s;
    let shoulder_h = 96.0 * s;
    let mut lb = hit(
        vx(330.0, s),
        vy(166.0, s),
        shoulder_w,
        shoulder_h,
        8.0,
        active(BTN_LEFT_SHOULDER),
        p,
    )
    .role("button")
    .label("LB")
    .fill(if active(BTN_LEFT_SHOULDER) {
        p.accent.alpha(0.20)
    } else {
        Color::TRANSPARENT
    })
    .border(1.0, Color::TRANSPARENT);
    let mut rb = hit(
        vx(1070.0, s),
        vy(166.0, s),
        shoulder_w,
        shoulder_h,
        8.0,
        active(BTN_RIGHT_SHOULDER),
        p,
    )
    .role("button")
    .label("RB")
    .fill(if active(BTN_RIGHT_SHOULDER) {
        p.accent.alpha(0.20)
    } else {
        Color::TRANSPARENT
    })
    .border(1.0, Color::TRANSPARENT);
    if interactive {
        lb = lb.on_drag(move |s, drag, tx| button_drag(s, drag, tx, BTN_LEFT_SHOULDER));
        rb = rb.on_drag(move |s, drag, tx| button_drag(s, drag, tx, BTN_RIGHT_SHOULDER));
    }
    stack = stack.child(lb).child(rb);

    // Stick caps move with the analog values. Draw them before the hit areas.
    let knob_d = 172.0 * s;
    let knob_r = knob_d / 2.0;
    for (center_x, center_y, x_val, y_val, _stick, _press_bit) in [
        (
            474.0,
            424.5,
            snap.pad.lx,
            snap.pad.ly,
            SimStick::Left,
            BTN_LEFT_THUMB,
        ),
        (
            1035.5,
            651.0,
            snap.pad.rx,
            snap.pad.ry,
            SimStick::Right,
            BTN_RIGHT_THUMB,
        ),
    ] {
        let cx = vx(center_x, s);
        let cy = vy(center_y, s);
        let dx = x_val as f32 / 32767.0 * 41.0 * s;
        let dy = y_val as f32 / 32767.0 * 41.0 * s;
        stack = stack.child(
            el().absolute(cx - knob_r + dx, cy - knob_r + dy)
                .size(knob_d, knob_d)
                .radius(knob_r)
                .fill(Color::srgb(0xd6cbbc))
                .border(1.5, Color::BLACK.alpha(0.22))
                .shadow(2.0, 3.0, p.shadow)
                .child(
                    el().size(6.0 * s, 6.0 * s)
                        .radius(3.0 * s)
                        .absolute((knob_d - 6.0 * s) / 2.0, (knob_d - 6.0 * s) / 2.0)
                        .fill(Color::BLACK.alpha(0.16)),
                ),
        );
    }

    let stick_r = 113.0 * s;
    let stick_d = stick_r * 2.0;
    for (center_x, center_y, stick, press_bit, label) in [
        (
            474.0,
            424.5,
            SimStick::Left,
            BTN_LEFT_THUMB,
            "左摇杆，按下为 L3",
        ),
        (
            1035.5,
            651.0,
            SimStick::Right,
            BTN_RIGHT_THUMB,
            "右摇杆，按下为 R3",
        ),
    ] {
        let mut area = el()
            .absolute(vx(center_x, s) - stick_r, vy(center_y, s) - stick_r)
            .size(stick_d, stick_d)
            .radius(stick_r)
            .role("slider")
            .label(label)
            .fill(if active(press_bit) {
                p.accent.alpha(0.14)
            } else {
                Color::TRANSPARENT
            });
        if active(press_bit) {
            area = area.border(2.0, p.accent);
        }
        if interactive {
            area = area.on_drag(move |s: &mut Cool, drag: &mut Drag, tx: &mut Tx| {
                if drag.phase == Phase::Up {
                    s.sim_stick(stick, 0, 0);
                    tx.instant();
                    return;
                }
                let radius = drag.w.min(drag.h) * 0.5;
                let cx = drag.w * 0.5;
                let cy = drag.h * 0.5;
                let nx = ((drag.x - cx) / radius * 32767.0).clamp(-32767.0, 32767.0) as i16;
                let ny = ((drag.y - cy) / radius * 32767.0).clamp(-32767.0, 32767.0) as i16;
                s.sim_stick(stick, nx, ny);
                tx.instant();
            });
        }
        stack = stack.child(area);
    }

    // D-pad: four arms (rectangles from the original clip paths).
    for (x0, y0, w0, h0, bit, label) in [
        (626.0, 546.0, 68.0, 71.5, BTN_DPAD_UP, "D-Pad Up"),
        (626.0, 686.0, 68.0, 72.0, BTN_DPAD_DOWN, "D-Pad Down"),
        (554.0, 617.5, 72.0, 68.5, BTN_DPAD_LEFT, "D-Pad Left"),
        (694.0, 617.5, 72.0, 68.5, BTN_DPAD_RIGHT, "D-Pad Right"),
    ] {
        let mut arm = hit(
            vx(x0, s),
            vy(y0, s),
            w0 * s,
            h0 * s,
            4.0 * s,
            active(bit),
            p,
        )
        .role("button")
        .label(label);
        if interactive {
            arm = arm.on_drag(move |s, drag, tx| button_drag(s, drag, tx, bit));
        }
        stack = stack.child(arm);
    }

    // View (back) and Menu (start) mini buttons.
    for (cx, cy, bit, label) in [
        (745.0, 419.5, BTN_BACK, "返回"),
        (949.0, 419.5, BTN_START, "开始"),
    ] {
        let d = 62.0 * s;
        let mut b = hit(
            vx(cx, s) - d / 2.0,
            vy(cy, s) - d / 2.0,
            d,
            d,
            d / 2.0,
            active(bit),
            p,
        )
        .role("button")
        .label(label);
        if interactive {
            b = b.on_drag(move |s, drag, tx| button_drag(s, drag, tx, bit));
        }
        stack = stack.child(b);
    }

    // Face buttons.
    for (cx, cy, bit, label) in [
        (1216.5, 324.0, BTN_Y, "Y"),
        (1316.5, 424.5, BTN_B, "B"),
        (1216.5, 525.5, BTN_A, "A"),
        (1115.5, 424.5, BTN_X, "X"),
    ] {
        let d = 90.0 * s;
        let mut b = hit(
            vx(cx, s) - d / 2.0,
            vy(cy, s) - d / 2.0,
            d,
            d,
            d / 2.0,
            active(bit),
            p,
        )
        .role("button")
        .label(label);
        if interactive {
            b = b.on_drag(move |s, drag, tx| button_drag(s, drag, tx, bit));
        }
        stack = stack.child(b);
    }

    el().size(width, height)
        .opacity(if connected { 1.0 } else { 0.42 })
        .child(stack)
}

fn hit(x: f32, y: f32, w: f32, h: f32, radius: f32, active: bool, p: &Palette) -> El {
    let mut e = el()
        .absolute(x, y)
        .size(w, h)
        .radius(radius)
        .fill(if active {
            p.accent.alpha(0.30)
        } else {
            Color::TRANSPARENT
        });
    if active {
        e = e.border(2.0, p.accent);
    }
    e
}

fn trigger_hit(x: f32, y: f32, w: f32, h: f32, value: u8, connected: bool, p: &Palette) -> El {
    let alpha = 0.06 + (value as f32 / 255.0) * 0.55;
    el().absolute(x, y)
        .size(w, h)
        .radius(6.0)
        .fill(if connected {
            p.accent.alpha(alpha)
        } else {
            Color::TRANSPARENT
        })
        .border(1.0, Color::TRANSPARENT)
}

fn button_drag(s: &mut Cool, drag: &mut Drag, tx: &mut Tx, bit: u16) {
    match drag.phase {
        Phase::Down => {
            s.sim_button(bit, true);
            tx.instant();
        }
        Phase::Up => {
            s.sim_button(bit, false);
            tx.instant();
        }
        _ => {}
    }
}

/// Build the drag handler for a trigger. Kept as a helper so the caller can
/// add the correct axis and value without duplicating closure code.
pub fn trigger_handler(trigger: SimTrigger) -> impl Fn(&mut Cool, &mut Drag, &mut Tx) + 'static {
    move |s, drag, tx| match drag.phase {
        Phase::Down => {
            s.sim_trigger(trigger, 255);
            tx.instant();
        }
        Phase::Up => {
            s.sim_trigger(trigger, 0);
            tx.instant();
        }
        _ => {}
    }
}
