use glam::{Mat4, Vec2, Vec3};

use super::smoothing::approach;
use super::{CameraView, Projection, Turntable};
use crate::geometry::Aabb;

/// Range the user may orbit and zoom within.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitLimits {
    pub min_pitch: f32,
    pub max_pitch: f32,
    pub min_distance: f32,
    pub max_distance: f32,
}

impl Default for OrbitLimits {
    fn default() -> Self {
        let almost_vertical = 89f32.to_radians();
        Self {
            min_pitch: -almost_vertical,
            max_pitch: almost_vertical,
            min_distance: 0.05,
            max_distance: 100.0,
        }
    }
}

/// Spherical coordinates of the camera around its focus point.
#[derive(Debug, Clone, Copy, PartialEq)]
struct OrbitPose {
    focus: Vec3,
    distance: f32,
    yaw: f32,
    pitch: f32,
}

impl OrbitPose {
    fn eye(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        let direction = Vec3::new(sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch);
        self.focus + direction * self.distance
    }

    /// Whether two poses are visually indistinguishable.
    fn is_close_to(&self, other: &Self) -> bool {
        const ANGLE_EPSILON: f32 = 1e-4;
        const RELATIVE_EPSILON: f32 = 1e-4;
        let length_epsilon = self.distance * RELATIVE_EPSILON;

        (self.yaw - other.yaw).abs() < ANGLE_EPSILON
            && (self.pitch - other.pitch).abs() < ANGLE_EPSILON
            && (self.distance - other.distance).abs() < length_epsilon
            && self.focus.distance(other.focus) < length_epsilon
    }

    fn approach(&self, goal: &Self, sharpness: f32, dt: f32) -> Self {
        let step = |current, target| approach(current, target, sharpness, dt);
        Self {
            focus: Vec3::new(
                step(self.focus.x, goal.focus.x),
                step(self.focus.y, goal.focus.y),
                step(self.focus.z, goal.focus.z),
            ),
            distance: step(self.distance, goal.distance),
            yaw: step(self.yaw, goal.yaw),
            pitch: step(self.pitch, goal.pitch),
        }
    }
}

/// Orbit camera tuned for inspecting a garment on a form.
///
/// Input moves a *goal* pose; the visible pose eases towards it every frame,
/// giving smooth, inertial motion without overshoot.
#[derive(Debug, Clone)]
pub struct OrbitCamera {
    current: OrbitPose,
    goal: OrbitPose,
    pub projection: Projection,
    pub limits: OrbitLimits,
    pub turntable: Turntable,
    /// Follow rate in 1/s; see [`approach`].
    pub sharpness: f32,
}

impl OrbitCamera {
    const ZOOM_FACTOR_PER_STEP: f32 = 0.9;
    const FRAMING_MARGIN: f32 = 1.15;

    pub fn new(projection: Projection) -> Self {
        let pose = OrbitPose {
            focus: Vec3::ZERO,
            distance: 3.0,
            yaw: 0.0,
            pitch: 0.0,
        };
        Self {
            current: pose,
            goal: pose,
            projection,
            limits: OrbitLimits::default(),
            turntable: Turntable::default(),
            sharpness: 14.0,
        }
    }

    /// Positions the camera to show `bounds` entirely, viewed from the front.
    pub fn frame(&mut self, bounds: &Aabb) {
        if bounds.is_empty() {
            return;
        }
        let radius = bounds.bounding_radius().max(f32::EPSILON);
        let half_fov = self.projection.vertical_fov_radians * 0.5;
        let fitting_distance = radius / half_fov.sin() * Self::FRAMING_MARGIN;

        self.limits.min_distance = radius * 0.05;
        self.limits.max_distance = fitting_distance * 10.0;
        self.projection.near = (radius * 0.01).max(1e-4);
        self.goal = OrbitPose {
            focus: bounds.center(),
            distance: fitting_distance,
            yaw: 0.0,
            pitch: 0.0,
        };
    }

    /// Rotates by `delta` radians (x: yaw, y: pitch).
    pub fn rotate(&mut self, delta: Vec2) {
        self.goal.yaw -= delta.x;
        self.goal.pitch = (self.goal.pitch + delta.y).clamp(self.limits.min_pitch, self.limits.max_pitch);
    }

    /// Slides the focus point in the view plane by a fraction of the viewport.
    pub fn pan(&mut self, viewport_fraction: Vec2) {
        let visible_height = 2.0 * self.goal.distance * (self.projection.vertical_fov_radians * 0.5).tan();
        let view = Mat4::look_at_rh(self.goal.eye(), self.goal.focus, Vec3::Y);
        let right = view.row(0).truncate();
        let up = view.row(1).truncate();
        self.goal.focus += (-right * viewport_fraction.x + up * viewport_fraction.y) * visible_height;
    }

    /// Orbits by a pointer drag of `pixels` in a viewport `viewport_height`
    /// pixels tall. Dragging the full height turns half a revolution.
    pub fn orbit_by_pixels(&mut self, pixels: Vec2, viewport_height: f32) {
        self.rotate(pixels * (std::f32::consts::PI / viewport_height.max(1.0)));
    }

    /// Pans so the point under the pointer follows a drag of `pixels`.
    pub fn pan_by_pixels(&mut self, pixels: Vec2, viewport_height: f32) {
        self.pan(pixels / viewport_height.max(1.0));
    }

    /// Positive steps move closer, negative steps move away.
    pub fn zoom(&mut self, steps: f32) {
        let scaled = self.goal.distance * Self::ZOOM_FACTOR_PER_STEP.powf(steps);
        self.goal.distance = scaled.clamp(self.limits.min_distance, self.limits.max_distance);
    }

    /// Advances smoothing and the turntable by one frame.
    pub fn update(&mut self, dt_seconds: f32) {
        let turn = self.turntable.yaw_delta(dt_seconds);
        self.goal.yaw += turn;
        self.current.yaw += turn;
        self.current = self.current.approach(&self.goal, self.sharpness, dt_seconds);
    }

    /// Whether another frame would look different from the last one.
    /// Lets front-ends stop rendering while the garment is at rest.
    pub fn is_animating(&self) -> bool {
        self.turntable.enabled || !self.current.is_close_to(&self.goal)
    }

    pub fn view(&self, aspect_ratio: f32) -> CameraView {
        let eye = self.current.eye();
        CameraView {
            view: Mat4::look_at_rh(eye, self.current.focus, Vec3::Y),
            projection: self.projection.matrix(aspect_ratio),
            eye,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settled(mut camera: OrbitCamera) -> OrbitCamera {
        camera.update(10.0);
        camera
    }

    #[test]
    fn pitch_is_clamped_to_limits() {
        let mut camera = OrbitCamera::new(Projection::default());
        camera.rotate(Vec2::new(0.0, 100.0));
        assert_eq!(camera.goal.pitch, camera.limits.max_pitch);
    }

    #[test]
    fn dragging_the_full_viewport_height_turns_half_a_revolution() {
        let mut camera = OrbitCamera::new(Projection::default());
        camera.orbit_by_pixels(Vec2::new(500.0, 0.0), 500.0);
        assert!((camera.goal.yaw + std::f32::consts::PI).abs() < 1e-6);
    }

    #[test]
    fn eye_sits_at_the_orbit_distance_from_the_focus() {
        let camera = OrbitCamera::new(Projection::default());
        assert!((camera.view(1.0).eye.length() - 3.0).abs() < 1e-5);
    }

    #[test]
    fn view_looks_at_the_focus() {
        let camera = OrbitCamera::new(Projection::default());
        let view = camera.view(1.0).view;
        let focus_in_view = view.transform_point3(Vec3::ZERO);
        assert!(focus_in_view.x.abs() < 1e-5 && focus_in_view.y.abs() < 1e-5);
        assert!(focus_in_view.z < 0.0, "right-handed view looks down -Z");
    }

    #[test]
    fn panning_moves_the_focus_perpendicular_to_the_view() {
        let mut camera = OrbitCamera::new(Projection::default());
        camera.pan(Vec2::new(0.1, 0.0));
        let camera = settled(camera);
        let displacement = camera.current.focus; // the focus started at the origin
        let forward = (camera.current.focus - camera.view(1.0).eye).normalize();
        assert!(displacement.length() > 0.0);
        assert!(displacement.dot(forward).abs() < 1e-4);
    }

    #[test]
    fn zoom_out_never_passes_maximum_distance() {
        let mut camera = OrbitCamera::new(Projection::default());
        camera.zoom(-1000.0);
        assert_eq!(camera.goal.distance, camera.limits.max_distance);
    }

    #[test]
    fn framing_empty_bounds_changes_nothing() {
        let mut camera = OrbitCamera::new(Projection::default());
        let before = camera.goal;
        camera.frame(&Aabb::EMPTY);
        assert_eq!(camera.goal, before);
    }

    #[test]
    fn turntable_advances_yaw_without_lag() {
        let mut camera = OrbitCamera::new(Projection::default());
        camera.turntable.toggle();
        camera.update(1.0);
        assert_eq!(camera.current.yaw, camera.goal.yaw);
        assert!(camera.goal.yaw > 0.0);
    }

    #[test]
    fn camera_at_rest_is_not_animating() {
        assert!(!OrbitCamera::new(Projection::default()).is_animating());
    }

    #[test]
    fn camera_animates_until_it_reaches_its_goal() {
        let mut camera = OrbitCamera::new(Projection::default());
        camera.zoom(3.0);
        assert!(camera.is_animating());
        assert!(!settled(camera).is_animating());
    }

    #[test]
    fn running_turntable_always_animates() {
        let mut camera = OrbitCamera::new(Projection::default());
        camera.turntable.toggle();
        assert!(settled(camera).is_animating());
    }

    #[test]
    fn zoom_never_passes_minimum_distance() {
        let mut camera = OrbitCamera::new(Projection::default());
        camera.zoom(1000.0);
        assert_eq!(camera.goal.distance, camera.limits.min_distance);
    }

    #[test]
    fn framing_centres_the_bounds_in_front_of_the_camera() {
        let mut camera = OrbitCamera::new(Projection::default());
        let bounds = Aabb::from_points([Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)]);
        camera.frame(&bounds);
        let camera = settled(camera);

        let eye = camera.view(1.0).eye;
        assert!(eye.x.abs() < 1e-3);
        assert!((eye.y - 1.0).abs() < 1e-3);
        assert!(eye.z > bounds.max.z);
    }

    #[test]
    fn framed_bounds_fit_inside_the_vertical_field_of_view() {
        let mut camera = OrbitCamera::new(Projection::default());
        let bounds = Aabb::from_points([Vec3::splat(-1.0), Vec3::splat(1.0)]);
        camera.frame(&bounds);
        let camera = settled(camera);

        let distance = camera.view(1.0).eye.distance(bounds.center());
        let half_fov = camera.projection.vertical_fov_radians * 0.5;
        assert!(bounds.bounding_radius() / distance <= half_fov.sin());
    }
}
