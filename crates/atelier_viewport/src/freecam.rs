use std::rc::Rc;

use atelier_document::Place;
use glam::Vec3;
use r_object::render::{ViewRequest, camera::CameraSpec};
use rbx_dom_weak::types::{CFrame, Matrix3, Variant, Vector3};

const LOOK_RADIANS_PER_POINT: f32 = 0.005;
const PAN_STUDS_PER_POINT: f32 = 0.05;
const WHEEL_STUDS_PER_POINT: f32 = 0.1;
const FLY_STUDS_PER_SECOND: f32 = 80.0;
const SLOW_FLY_STUDS_PER_SECOND: f32 = 20.0;
const MAX_PITCH: f32 = 1.55;

pub struct Freecam {
    position: Vec3,
    yaw: f32,
    pitch: f32,
    fov: f32,
}

impl Default for Freecam {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 10.0, 20.0),
            yaw: 0.0,
            pitch: -0.3,
            fov: 70.0,
        }
    }
}

impl Freecam {
    pub fn from_place(place: &Place) -> Self {
        let camera = place.world().camera;
        let reflection = place.reflection();

        let cframe = reflection
            .name_id("CFrame")
            .and_then(|name| match place.get(camera, name) {
                Some(r_engine::Value::Dom(value)) => match &*value {
                    Variant::CFrame(cframe) => Some(*cframe),
                    _ => None,
                },
                _ => None,
            });
        let fov =
            reflection
                .name_id("FieldOfView")
                .and_then(|name| match place.get(camera, name) {
                    Some(r_engine::Value::Number(fov)) => Some(fov as f32),
                    _ => None,
                });

        let mut freecam = cframe.map_or_else(Self::default, |cframe| Self::from_cframe(&cframe));
        if let Some(fov) = fov {
            freecam.fov = fov;
        }
        freecam
    }

    pub fn write_to(&self, place: &Place) {
        let Some(name) = place.reflection().name_id("CFrame") else {
            return;
        };
        let value = r_engine::Value::Dom(Rc::new(Variant::CFrame(self.cframe())));
        if let Err(error) = place.set(place.world().camera, name, value) {
            log::warn!("viewport: couldn't write the camera back: {error:#}");
        }
    }

    fn from_cframe(cframe: &CFrame) -> Self {
        let rows = &cframe.orientation;
        let back = Vec3::new(rows.x.z, rows.y.z, rows.z.z);
        let look = (-back).normalize_or(Vec3::NEG_Z);
        Self {
            position: Vec3::new(cframe.position.x, cframe.position.y, cframe.position.z),
            yaw: (-look.x).atan2(-look.z),
            pitch: look.y.clamp(-1.0, 1.0).asin().clamp(-MAX_PITCH, MAX_PITCH),
            ..Self::default()
        }
    }

    fn cframe(&self) -> CFrame {
        let [r0, r1, r2] = self.rotation_rows();
        let p = self.position;
        CFrame::new(
            Vector3::new(p.x, p.y, p.z),
            Matrix3::new(
                Vector3::new(r0[0], r0[1], r0[2]),
                Vector3::new(r1[0], r1[1], r1[2]),
                Vector3::new(r2[0], r2[1], r2[2]),
            ),
        )
    }

    fn rotation_rows(&self) -> [[f32; 3]; 3] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        [
            [cy, sy * sp, sy * cp],
            [0.0, cp, -sp],
            [-sy, cy * sp, cy * cp],
        ]
    }

    fn axes(&self) -> (Vec3, Vec3, Vec3) {
        let [r0, r1, r2] = self.rotation_rows();
        let right = Vec3::new(r0[0], r1[0], r2[0]);
        let up = Vec3::new(r0[1], r1[1], r2[1]);
        let back = Vec3::new(r0[2], r1[2], r2[2]);
        (right, up, -back)
    }

    pub fn update(&mut self, ui: &egui::Ui, response: &egui::Response) -> bool {
        let before = (self.position, self.yaw, self.pitch);

        if response.dragged_by(egui::PointerButton::Secondary) {
            let delta = response.drag_delta() * LOOK_RADIANS_PER_POINT;
            self.yaw -= delta.x;
            self.pitch = (self.pitch - delta.y).clamp(-MAX_PITCH, MAX_PITCH);
        }

        let (right, up, look) = self.axes();

        if response.dragged_by(egui::PointerButton::Middle) {
            let delta = response.drag_delta() * PAN_STUDS_PER_POINT;
            self.position += -right * delta.x + up * delta.y;
        }

        if response.hovered() {
            let scroll = ui.input(|input| input.smooth_scroll_delta.y);
            self.position += look * scroll * WHEEL_STUDS_PER_POINT;
        }

        if (response.hovered() || response.dragged()) && !ui.ctx().wants_keyboard_input() {
            ui.input(|input| {
                let speed = if input.modifiers.shift {
                    SLOW_FLY_STUDS_PER_SECOND
                } else {
                    FLY_STUDS_PER_SECOND
                } * input.stable_dt;
                let mut held_direction = Vec3::ZERO;
                for (key, axis) in [
                    (egui::Key::W, look),
                    (egui::Key::S, -look),
                    (egui::Key::D, right),
                    (egui::Key::A, -right),
                    (egui::Key::E, Vec3::Y),
                    (egui::Key::Q, -Vec3::Y),
                ] {
                    if input.key_down(key) {
                        held_direction += axis;
                    }
                }
                self.position += held_direction.normalize_or_zero() * speed;
            });
        }

        let moved = before != (self.position, self.yaw, self.pitch);
        if moved {
            ui.ctx().request_repaint();
        }
        moved
    }

    pub fn view(&self, [width, height]: [u32; 2]) -> ViewRequest {
        let [r0, r1, r2] = self.rotation_rows();
        let p = self.position;
        ViewRequest {
            width,
            height,
            camera: CameraSpec::CFrame {
                components: [
                    p.x, p.y, p.z, r0[0], r0[1], r0[2], r1[0], r1[1], r1[2], r2[0], r2[1], r2[2],
                ],
                fov: self.fov,
                near: None,
            },
            texture: true,
            ..Default::default()
        }
    }
}
