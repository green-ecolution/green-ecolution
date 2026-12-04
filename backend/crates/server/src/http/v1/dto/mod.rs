pub mod comment;
pub mod dashboard;
pub mod info;
pub mod module;
pub mod organization;
pub mod plan;
pub mod plugin;
pub(crate) use module_kit::http::region;
pub mod role;
pub mod routing;
pub mod sensor;
pub mod settings;
pub mod user;
pub mod vehicle;

pub(crate) use module_kit::http::{
    dto::{ListResponse, SortOrderParam, TransferRequest},
    sensor::{DataHealth, SensorStatus},
};

use domain::vehicle::{
    DrivingLicense as DomainDrivingLicense, VehicleAvailability as DomainVehicleAvailability,
    VehicleStatus as DomainVehicleStatus, VehicleType as DomainVehicleType,
};

/// European driving license category required to operate a vehicle.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[schema(example = "BE")]
pub enum DrivingLicense {
    /// Standard car license (up to 3.5t).
    B,
    /// Car license with trailer (up to 3.5t + trailer).
    BE,
    /// Truck license (over 3.5t).
    C,
    /// Truck license with trailer.
    CE,
}

/// Whether a vehicle may be assigned at all. Set by hand; the only
/// part of a vehicle's state the system cannot observe for itself.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(example = "available")]
pub enum VehicleAvailability {
    /// Vehicle may be assigned to an operation plan.
    Available,
    /// Vehicle is temporarily out of service (e.g. maintenance).
    #[serde(rename = "not_available", alias = "not available")]
    NotAvailable,
}

/// Operational status of a vehicle. Read-only: derived from the
/// vehicle's availability and the operation plans it is assigned to.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(example = "available")]
pub enum VehicleStatus {
    /// Vehicle is currently in use on an operation plan.
    Active,
    /// Vehicle is available for assignment.
    Available,
    /// Vehicle is temporarily unavailable (e.g. maintenance).
    #[serde(rename = "not_available", alias = "not available")]
    NotAvailable,
}

/// Classification of a vehicle.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(example = "transporter")]
pub enum VehicleType {
    /// Self-propelled vehicle.
    Transporter,
    /// Towed unit attached to a transporter.
    Trailer,
}

/// Availability status of a user.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(example = "available")]
pub enum UserStatus {
    /// User is available for operation plan assignments.
    Available,
    /// User is currently absent.
    Absent,
}

// -- From impls: DTO -> Domain --

impl From<VehicleAvailability> for DomainVehicleAvailability {
    fn from(value: VehicleAvailability) -> Self {
        match value {
            VehicleAvailability::Available => Self::Available,
            VehicleAvailability::NotAvailable => Self::NotAvailable,
        }
    }
}

impl From<VehicleType> for DomainVehicleType {
    fn from(value: VehicleType) -> Self {
        match value {
            VehicleType::Transporter => Self::Transporter,
            VehicleType::Trailer => Self::Trailer,
        }
    }
}

impl From<DrivingLicense> for DomainDrivingLicense {
    fn from(value: DrivingLicense) -> Self {
        match value {
            DrivingLicense::B => Self::B,
            DrivingLicense::BE => Self::BE,
            DrivingLicense::C => Self::C,
            DrivingLicense::CE => Self::CE,
        }
    }
}

impl From<VehicleStatus> for DomainVehicleStatus {
    fn from(value: VehicleStatus) -> Self {
        match value {
            VehicleStatus::Active => Self::Active,
            VehicleStatus::Available => Self::Available,
            VehicleStatus::NotAvailable => Self::NotAvailable,
        }
    }
}

// -- From impls: Domain -> DTO --

impl From<DomainDrivingLicense> for DrivingLicense {
    fn from(value: DomainDrivingLicense) -> Self {
        match value {
            DomainDrivingLicense::B => Self::B,
            DomainDrivingLicense::BE => Self::BE,
            DomainDrivingLicense::C => Self::C,
            DomainDrivingLicense::CE => Self::CE,
        }
    }
}

impl From<DomainVehicleStatus> for VehicleStatus {
    fn from(value: DomainVehicleStatus) -> Self {
        match value {
            DomainVehicleStatus::Active => Self::Active,
            DomainVehicleStatus::Available => Self::Available,
            DomainVehicleStatus::NotAvailable => Self::NotAvailable,
        }
    }
}

impl From<DomainVehicleAvailability> for VehicleAvailability {
    fn from(value: DomainVehicleAvailability) -> Self {
        match value {
            DomainVehicleAvailability::Available => Self::Available,
            DomainVehicleAvailability::NotAvailable => Self::NotAvailable,
        }
    }
}

impl From<DomainVehicleType> for VehicleType {
    fn from(value: DomainVehicleType) -> Self {
        match value {
            DomainVehicleType::Transporter => Self::Transporter,
            DomainVehicleType::Trailer => Self::Trailer,
        }
    }
}

#[cfg(test)]
mod wire_format_tests {
    use super::*;

    /// A value with a space cannot serve as an i18n key segment, and
    /// `not competed` was a typo carried over from the Go backend.
    #[test]
    fn no_status_value_contains_a_space() {
        let values = [
            serde_json::to_string(&VehicleStatus::NotAvailable).unwrap(),
            serde_json::to_string(&plan::PlanStatus::NotCompleted).unwrap(),
        ];
        for value in &values {
            assert!(
                !value.contains(' '),
                "a wire value must be usable as a key segment, got {value}"
            );
        }
    }

    #[test]
    fn statuses_serialize_in_snake_case() {
        assert_eq!(
            serde_json::to_string(&VehicleStatus::NotAvailable).unwrap(),
            "\"not_available\""
        );
        assert_eq!(
            serde_json::to_string(&plan::PlanStatus::NotCompleted).unwrap(),
            "\"not_completed\""
        );
    }

    /// The rename would otherwise be a breaking change. Accepting the old
    /// spelling on input keeps every existing caller working.
    #[test]
    fn the_previous_spellings_are_still_accepted_on_input() {
        assert_eq!(
            serde_json::from_str::<VehicleStatus>("\"not available\"").unwrap(),
            VehicleStatus::NotAvailable
        );
        assert_eq!(
            serde_json::from_str::<plan::PlanStatus>("\"not competed\"").unwrap(),
            plan::PlanStatus::NotCompleted
        );
    }

    #[test]
    fn the_canonical_spellings_are_accepted_on_input() {
        assert_eq!(
            serde_json::from_str::<VehicleStatus>("\"not_available\"").unwrap(),
            VehicleStatus::NotAvailable
        );
        assert_eq!(
            serde_json::from_str::<plan::PlanStatus>("\"not_completed\"").unwrap(),
            plan::PlanStatus::NotCompleted
        );
    }
}
