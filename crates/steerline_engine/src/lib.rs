//! Motor de Steerline: modelo de vehículo y cálculo de trayectorias.
//! Unidades: metros y radianes.

pub mod clearance;
pub mod frame_steer;
pub mod free;
pub mod kinematics;
pub mod library;
pub mod line;
pub mod lock_to_lock;
pub mod model_3d;
pub mod path;
pub mod plan_view;
pub mod pursuit;
pub mod reverse;
pub mod side_friction;
pub mod side_view;
pub mod simulation;
pub mod speed;
pub mod sweep;
pub mod vehicle;

pub use vehicle::{
    Axle, BodyError, BodyHeight, BodyPart, HeightBasis, RearSteering, RearSteeringError,
    Silhouette, Source, Unit, Variant, Vehicle, VehicleError, MIN_REACH,
};
