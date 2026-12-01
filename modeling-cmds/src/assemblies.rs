//! Data types for assemblies and mates.
use std::collections::HashMap;

use bon::Builder;
use kittycad_point::Point3d;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    length_unit::LengthUnit,
    location::BodyLocation,
    shared::{Rotation, WhichEdge},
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
pub struct PartInstanceCreateInput {
    /// The client-assigned ID of the new part instance.
    pub part_instance_id: Uuid,
    /// The part definition to use for the new part instance.
    pub part_definition_id: Uuid,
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
    pub location: BodyLocation,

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

/// The placement of an item in an assembly.
/// This is in the coordinate system of the assembly's parent.
/// Translation should be applied before rotation.
///
/// This type describes both initial placements and the results of a solved assembly.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct AssemblyComponentPlacement {
    /// How to translate the item.
    /// Applied before rotation.
    pub translate_by: Point3d<LengthUnit>,
    /// How to rotate the item.
    /// Applied after rotation.
    pub rotate_by: Rotation,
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

/// A set of starting placements for one solve of an assembly definition.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct AssemblyPose {
    /// The client-assigned ID of the pose within the assembly definition.
    pub pose_id: Uuid,
    /// The starting placements of immediate children, keyed by their instance IDs.
    pub placements: HashMap<Uuid, AssemblyComponentPlacement>,
}

/// A solved assembly definition is an AssemblyInstance.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema, Builder)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "Assemblies.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct AssemblyInstance {
    /// The ID of this solved instance, taken from the solve command ID.
    pub assembly_instance_id: Uuid,
    /// The assembly definition used to create this instance.
    pub assembly_definition_id: Uuid,
    /// The selected starting pose in the assembly definition.
    pub pose_id: Uuid,
    /// Solved placements keyed by the instance IDs of the definition's immediate children.
    pub placements: HashMap<Uuid, AssemblyComponentPlacement>,
}
