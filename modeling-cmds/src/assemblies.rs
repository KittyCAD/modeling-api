//! Data types for assemblies and mates.

use std::collections::HashMap;

use bon::Builder;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    length_unit::LengthUnit,
    location::AnchorLocation,
    shared::{Point3d, Quaternion64, WhichEdge},
};

/// The direction used to orient an anchor on part geometry.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub enum AnchorOrientation {
    /// Use the face normal at the point on the face closest to the anchor location.
    FaceNormal {
        /// The face that supplies the normal.
        entity_id: Uuid,
    },

    /// Use the edge direction at the point on the edge closest to the anchor location.
    EdgeDirection {
        /// The edge that supplies the direction.
        which_edge: WhichEdge,
    },
}

/// A part instance to create as an immediate child of an assembly definition.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct PartInstanceCreateParams {
    /// The client-assigned ID of the new part instance.
    pub part_instance_id: Uuid,
    /// The part definition to use for the new part instance.
    pub part_definition_id: Uuid,
}

/// An assembly instance to create as an immediate child of an assembly definition.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct AssemblyInstanceCreateParams {
    /// The client-assigned ID of the new assembly instance.
    pub assembly_instance_id: Uuid,
    /// The child assembly definition to instantiate.
    pub assembly_definition_id: Uuid,
    /// The pose in the child assembly definition whose placements the instance will use.
    pub pose_id: Uuid,
}

/// Parameters for deriving and adjusting an anchor frame from part geometry.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct AnchorCreateParams {
    /// Where to place the anchor
    pub location: AnchorLocation,

    /// How to orient the anchor
    pub orientation: AnchorOrientation,

    /// These will get applied in order.
    #[serde(default)]
    #[builder(default)]
    pub transforms: Vec<AnchorTransform>,
}

/// An operation applied to an anchor frame in its local coordinates.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub enum AnchorTransform {
    /// Reverse the direction of the anchor's local Z axis.
    FlipZ {},

    /// Rotate about the anchor's local X axis.
    RotateAboutX {
        /// The rotation angle in degrees.
        degrees: f64,
    },

    /// Rotate about the anchor's local Y axis.
    RotateAboutY {
        /// The rotation angle in degrees.
        degrees: f64,
    },

    /// Rotate about the anchor's local Z axis.
    RotateAboutZ {
        /// The rotation angle in degrees.
        degrees: f64,
    },

    /// Translate the anchor in its local coordinate system.
    Translate {
        /// The displacement along the anchor's local axes.
        vector: Point3d<LengthUnit>,
    },
}

/// A constraint between two anchors in an assembly definition.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct Mate {
    /// Which two anchors are being constrained.
    pub targets: [MateTarget; 2],

    /// How to constrain the two anchors.
    pub mate_type: MateType,
}

/// An anchor on one of the part instances constrained by a mate.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct MateTarget {
    /// Which part is being mated?
    pub part_instance_id: Uuid,

    /// Which anchor on that part is being mated?
    pub anchor_id: Uuid,
}

/// How to constrain bodies in an assembly.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub enum MateType {
    /// Ball
    Spherical {},

    /// The two anchors must be this Euclidean distance apart.
    Distance {
        /// The desired distance.
        distance: LengthUnit,
    },

    /// Hinge
    Revolute {},

    /// Constrain the bodies to a single axis,
    /// while allowing them to rotate about and slide along that axis.
    Cylindrical {},

    /// Fixed, fastened
    Weld {},

    /// Slider
    Prismatic {},

    /// Hooke
    Universal {},

    /// The normals of these planes must be parallel.
    /// The planes can still slide in X and Y directions,
    /// or rotate around their normal.
    /// 3 degrees of freedom.
    Planar {},

    /// One chosen point on the second body stays in a plane attached to the first.
    /// That point can slide within the plane, and the body can rotate freely around that point.
    /// 5 degrees of freedom.
    PointOnPlane {},
}

/// The placement of an immediate child in its containing assembly's coordinate system.
/// Apply the rotation to a point in the child's coordinate system, **then** add the translation.
/// The result is the point in the assembly's coordinate system.
///
/// Used for starting poses and poses returned by the solver.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct AssemblyComponentPlacement {
    /// Unit quaternion with scalar coefficient `w` and vector coefficients `x`, `y`, and `z`.
    /// All four coefficients are `f64`.
    // Generate the schema inline to preserve the published single-precision Point4d schema.
    #[schemars(schema_with = "Quaternion64::json_schema")]
    pub rotation: Quaternion64,
    /// The child's origin in the containing assembly's coordinate system.
    /// Each coordinate is in millimeters on the wire.
    pub translation: Point3d<LengthUnit>,
}

/// A reference to a specific anchor on a part instance.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct QualifiedAnchorId {
    /// The ID of the anchor.
    pub anchor_id: Uuid,
    /// The ID of the part instance on which the anchor is defined.
    pub part_instance_id: Uuid,
    /// The assembly instance ID, if one is needed to qualify the part instance.
    pub assembly_instance_id: Option<Uuid>,
}

/// The placements of immediate children within an assembly definition.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct AssemblyPose {
    /// The client-assigned ID of the pose within the assembly definition.
    pub pose_id: Uuid,
    /// The placement of each specified child, keyed by its instance ID.
    pub placements: HashMap<Uuid, AssemblyComponentPlacement>,
}

/// The outcome reported by the engine after attempting to solve an assembly.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub enum AssemblySolveStatus {
    /// Every constraint error is within the allowed tolerance.
    Satisfied,
    /// The engine identified a set of constraints that cannot all be satisfied
    /// by any placement of the assembly's instances.
    Overconstrained,
    /// The solver stopped after reaching its configured limit on attempts to adjust placements.
    /// At least one constraint remains unmet at the returned pose. A satisfying pose may still exist.
    AttemptLimit,
}
