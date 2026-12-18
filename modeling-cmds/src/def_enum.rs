use kittycad_modeling_cmds_macros::define_modeling_cmd_enum;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use self::each_cmd::*;
use crate::{self as kittycad_modeling_cmds};

define_modeling_cmd_enum! {
    pub mod each_cmd {
        use std::collections::HashSet;

        use bon::Builder;
        use crate::{self as kittycad_modeling_cmds};
        use kittycad_modeling_cmds_macros::{ModelingCmdVariant};
        use parse_display_derive::{Display, FromStr};
        use schemars::JsonSchema;
        use serde::{Deserialize, Serialize};
        use uuid::Uuid;
        use crate::shared::CameraViewState;
        use crate::shared::MirrorAcross;

        use crate::{
            assemblies::{AnchorCreateParams, AssemblyPose, Mate, MateTarget, PartInstanceCreateParams},
            format::{Export3dFormat, OutputFormat2d, OutputFormat3d},
            id::ModelingCmdId,
            length_unit::LengthUnit,
            kcl_project::KclProject,
            shared::{
                Angle,
                RegionVersion,
                BlendType,
                BodyType,
                EdgeCutVersion,
                ComponentTransform,
                RelativeTo,
                CutType, CutTypeV2,
                CutStrategy,
                CameraMovement,
                DirectionType,
                EdgeSpecifier,
                EntityReference,
                ExtrudedFaceInfo, ExtrudeMethod, FilteredEdgeSelection,
                AnnotationOptions, AnnotationType, CameraDragInteractionType, Color, DistanceType, EntityType,
                PlanarFrame, ProjectionHiddenLineMode,
                PathComponentConstraintBound, PathComponentConstraintType, PathSegment, PerspectiveCameraParameters,
                Point2d, Point3d, ExtrudeReference, SceneSelectionType, SceneToolType, SurfaceEdgeReference, Opposite,
                Tolerance,
            },
            units,
        };

        /// Mike says this usually looks nice.
        fn default_animation_seconds() -> f64 {
            0.4
        }

        fn mm() -> crate::units::UnitLength {
            crate::units::UnitLength::Millimeters
        }

        /// Evaluates the position of a path in one shot (engine utility for kcl executor)
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EngineUtilEvaluatePath {
            /// The path in json form (the serialized result of the kcl Sketch/Path object
            pub path_json: String,

            /// The evaluation parameter (path curve parameter in the normalized domain [0, 1])
            pub t: f64,
        }

        /// Start a new path.
        #[derive(
            Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct StartPath {}

        /// Move the path's "pen".
        /// If you're in sketch mode, these coordinates are in the local coordinate system,
        /// not the world's coordinate system.
        /// For example, say you're sketching on the plane {x: (1,0,0), y: (0,1,0), origin: (0, 0, 50)}.
        /// In other words, the plane 50 units above the default XY plane. Then, moving the pen
        /// to (1, 1, 0) with this command uses local coordinates. So, it would move the pen to
        /// (1, 1, 50) in global coordinates.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct MovePathPen {
            /// The ID of the command which created the path.
            pub path: ModelingCmdId,
            /// Where the path's pen should be.
            pub to: Point3d<LengthUnit>,
        }

        /// Extend a path by adding a new segment which starts at the path's "pen".
        /// If no "pen" location has been set before (via `MovePen`), then the pen is at the origin.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ExtendPath {
            /// The ID of the command which created the path.
            pub path: ModelingCmdId,
            /// Segment to append to the path.
            /// This segment will implicitly begin at the current "pen" location.
            pub segment: PathSegment,
            /// Optional label to associate with the new path segment.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub label: Option<String>,
        }

        /// Command for extruding a solid 2d.
        /// With change reporting requested, a new solid from a regular planar profile can report its walls and caps.
        /// Engine omits it if full wall or cap identity is unavailable.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Extrude {
            /// Optional source-profile edge used to resolve wall IDs when requesting a change report.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub report_profile_edge: Option<Uuid>,
            /// Which sketch to extrude (legacy API).
            /// Must be a closed 2D solid. If `target_reference` is provided, the reference takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub target: Option<ModelingCmdId>,
            /// Edge specifier identifying the edge to extrude. If provided, this takes precedence over `target`.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub target_reference: Option<EdgeSpecifier>,
            /// How far off the plane to extrude
            /// This distance is relative to the target's plane, not an absolute coordinate.
            /// Symmetric extrusions will extrude outwards from both sides of the sketch to the length specified.
            pub distance: LengthUnit,
            /// What direction to extrude in. If None, the engine will extrude in the direction normal of the target's plane.
            /// Legacy field; if `direction_reference` is provided, the reference takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub direction: Option<DirectionType>,
            /// Edge specifier identifying the edge direction to use. If provided, this takes precedence over `direction`.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub direction_reference: Option<EdgeSpecifier>,
            /// What draft angle should be used in this extrusion?
            /// Negative values indicate an outward draft,
            /// while positive values indicate an inward draft
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub draft_angle: Option<Angle>,
            /// Which IDs should the new faces have?
            /// If this isn't given, the engine will generate IDs.
            #[serde(default)]
            pub faces: Option<ExtrudedFaceInfo>,
            /// Should the extrusion also extrude in the opposite direction?
            /// If so, this specifies its distance.
            #[serde(default)]
            #[builder(default)]
            pub opposite: Opposite<LengthUnit>,
            /// Should the extrusion create a new object or be part of the existing object.
            #[builder(default)]
            #[serde(default)]
            pub extrude_method: ExtrudeMethod,
            /// Only used if the extrusion is created from a face and extrude_method = Merge
            /// If true, coplanar faces will be merged and seams will be hidden.
            /// Otherwise, seams between the extrusion and original body will be shown.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub merge_coplanar_faces: Option<bool>,

            /// Should this extrude create a solid body or a surface?
            #[serde(default)]
            #[builder(default)]
            pub body_type: BodyType,
        }

        /// Command for extruding a solid 2d to a reference geometry.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ExtrudeToReference {
            /// Which sketch or edge to extrude (legacy API).
            ///
            /// Must be a closed 2D solid, or an edge for surface extrusions. Either
            /// `target` or `target_reference` must be provided.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub target: Option<ModelingCmdId>,
            /// Edge specifier identifying the source edge to extrude. If provided, this
            /// takes precedence over `target`.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub target_reference: Option<EdgeSpecifier>,
            /// Reference to extrude to.
            /// Extrusion occurs along the target's normal until it is as close to the reference as possible.
            pub reference: ExtrudeReference,
            /// Which IDs should the new faces have?
            /// If this isn't given, the engine will generate IDs.
            #[serde(default)]
            pub faces: Option<ExtrudedFaceInfo>,
            /// Should the extrusion create a new object or be part of the existing object.
            #[serde(default)]
            #[builder(default)]
            pub extrude_method: ExtrudeMethod,
            /// Should this extrude create a solid body or a surface?
            #[serde(default)]
            #[builder(default)]
            pub body_type: BodyType,
        }

        fn default_twist_extrude_section_interval() -> Angle {
            Angle::from_degrees(15.0)
        }

        /// Command for twist extruding a solid 2d.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct TwistExtrude {
            /// Which sketch to extrude.
            /// Must be a closed 2D solid.
            pub target: ModelingCmdId,
            /// How far off the plane to extrude
            pub distance: LengthUnit,
            /// Which IDs should the new faces have?
            /// If this isn't given, the engine will generate IDs.
            #[serde(default)]
            pub faces: Option<ExtrudedFaceInfo>,
            /// Center to twist about (relative to plane's origin)
            /// Defaults to `[0, 0]` i.e. the plane's origin
            #[serde(default)]
            #[builder(default)]
            pub center_2d: Point2d<f64>,
            /// Total rotation of the section
            pub total_rotation_angle: Angle,
            /// Angle step interval (converted to whole number degrees and bounded between 4° and 90°)
            #[serde(default = "default_twist_extrude_section_interval")]
            #[builder(default = default_twist_extrude_section_interval())]
            pub angle_step_size: Angle,
            /// The twisted surface loft tolerance
            pub tolerance: LengthUnit,
            /// Should this extrude create a solid body or a surface?
            #[serde(default)]
            #[builder(default)]
            pub body_type: BodyType,
        }

        /// Extrude the object along a path.
        /// A regular solid sweep can report walls and caps for its profile. Sectional sweeps omit the report.
        #[derive(
            Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Sweep {
            /// Optional source-profile edge used to resolve wall IDs when requesting a change report.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub report_profile_edge: Option<Uuid>,
            /// Which sketch to sweep.
            /// Must be a closed 2D solid.
            pub target: ModelingCmdId,
            /// Path along which to sweep.
            pub trajectory: ModelingCmdId,
            /// If true, the sweep will be broken up into sub-sweeps (extrusions, revolves, sweeps) based on the trajectory path components.
            pub sectional: bool,
            /// The maximum acceptable surface gap computed between the revolution surface joints. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
            /// Should this sweep create a solid body or a surface?
            #[serde(default)]
            #[builder(default)]
            pub body_type: BodyType,
            /// What is this sweep relative to?
            /// Deprecated; please use `translate_profile_to_path` and `orient_profile_perpendicular` instead.
            #[serde(default)]
            pub relative_to: Option<RelativeTo>,
            /// What version of the sweeping algorithm to use. If None, or zero, the engine's
            /// default algorithm will be used
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub version: Option<u8>,
            /// If true, the profile being swept will be moved to the path being swept along,
            /// before the sweep starts.
            /// If false, the profile stays where it is, and the sweep starts from there.
            /// Defaults to false.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub translate_profile_to_path: Option<bool>,
            /// If true, before the sweep starts, the profile will be re-oriented
            /// so that it is perpendicular to the path being swept along.
            /// If false, the profile is left in its current orientation.
            /// Defaults to false.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub orient_profile_perpendicular: Option<bool>,
            /// If orient_profile_perpendicular is true, the sketch shall be oriented such that the
            /// local Y axis of the sketch will be oriented to align with this element as much as
            /// possible.
            /// Defaults to +Z if not set
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub projected_axis: Option<DirectionType>,
        }

        /// Command for revolving a solid 2d.
        /// A solid revolve can report walls and caps. A closed revolution can report walls with no caps.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Revolve {
            /// Optional source-profile edge used to resolve wall IDs when requesting a change report.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub report_profile_edge: Option<Uuid>,
            /// Which sketch to revolve.
            /// Must be a closed 2D solid.
            pub target: ModelingCmdId,
            /// The origin of the extrusion axis
            pub origin: Point3d<LengthUnit>,
            /// The axis of the extrusion (taken from the origin)
            pub axis: Point3d<f64>,
            /// If true, the axis is interpreted within the 2D space of the solid 2D's plane
            pub axis_is_2d: bool,
            /// The signed angle of revolution (in degrees, must be <= 360 in either direction)
            pub angle: Angle,
            /// The maximum acceptable surface gap computed between the revolution surface joints. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
            /// Should the revolution also revolve in the opposite direction along the given axis?
            /// If so, this specifies its angle.
            #[serde(default)]
            #[builder(default)]
            pub opposite: Opposite<Angle>,
            /// Should this extrude create a solid body or a surface?
            #[serde(default)]
            #[builder(default)]
            pub body_type: BodyType,
        }

        /// Command for shelling a solid3d face
        /// With change reporting requested, an inward offset for a single opening or
        /// a closed hollow can report each new inside face and its source outside face.
        /// A retained opening cap keeps its UUID as the rim when the report is present.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dShellFace {
            /// Which Solid3D is being shelled.
            pub object_id: Uuid,
            /// Which faces to remove, leaving only the shell.
            pub face_ids: Vec<Uuid>,
            /// How thick the shell should be.
            /// Smaller values mean a thinner shell.
            pub shell_thickness: LengthUnit,
            /// If true, the Solid3D is made hollow instead of removing the selected faces
            #[serde(default)]
            #[builder(default)]
            pub hollow: bool,
        }

        /// Command for joining a Surface (non-manifold) body back to a Solid.
        /// All of the surfaces should already be contained within the body mated topologically.
        /// This operation should be the final step after a sequence of Solid modeling commands such as
        /// BooleanImprint, EntityDeleteChildren, Solid3dFlipFace
        /// If successful, the new body type will become "Solid".
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dJoin {
            /// Which Solid3D is being joined.
            pub object_id: Uuid,
        }

        /// Command for joining multiple Surfaces (non-manifold) to a Solid.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dMultiJoin {
            /// Which bodies are being joined.
            pub object_ids: Vec<Uuid>,
            /// The maximum acceptable surface gap computed between the joints. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
        }


        /// Command for creating a blend between the edge of two given surfaces
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SurfaceBlend {
            /// The two surfaces that the blend will span between
            #[schemars(length(min = 2, max = 2))]
            pub surfaces: Vec<SurfaceEdgeReference>,
            /// The type of blend to use.
            #[serde(default)]
            #[builder(default)]
            pub blend_type: BlendType,
        }

        /// What is the UUID of this body's n-th edge?
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetEdgeUuid {
            /// The Solid3D parent who owns the edge
            pub object_id: Uuid,

            /// The primitive index of the edge being queried.
            pub edge_index: u32,
        }

        /// What is the UUID of this body's n-th face?
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetFaceUuid {
            /// The Solid3D parent who owns the face
            pub object_id: Uuid,

            /// The primitive index of the face being queried.
            pub face_index: u32,
        }

        /// Retrieves the body type.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetBodyType {
            /// The Solid3D whose body type is being queried.
            pub object_id: Uuid,
        }

        /// Command for revolving a solid 2d about a brep edge
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct RevolveAboutEdge {
            /// Which sketch to revolve.
            /// Must be a closed 2D solid.
            pub target: ModelingCmdId,
            /// The edge to use as the axis of revolution, must be linear and lie in the plane of the solid
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub edge_id: Option<Uuid>,
            /// Edge reference to use as the axis of revolution (new API).
            /// If both `edge_id` and `edge_reference` are provided, `edge_reference` takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub edge_reference: Option<EdgeSpecifier>,
            /// The signed angle of revolution (in degrees, must be <= 360 in either direction)
            pub angle: Angle,
            /// The maximum acceptable surface gap computed between the revolution surface joints. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
            /// Should the revolution also revolve in the opposite direction along the given axis?
            /// If so, this specifies its angle.
            #[serde(default)]
            #[builder(default)]
            pub opposite: Opposite<Angle>,
            /// Should this extrude create a solid body or a surface?
            #[serde(default)]
            #[builder(default)]
            pub body_type: BodyType,
        }

        /// Command for lofting sections to create a solid
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Loft {
            /// The closed section curves to create a lofted solid from.
            /// Currently, these must be Solid2Ds
            pub section_ids: Vec<Uuid>,
            /// Degree of the interpolation. Must be greater than zero.
            /// For example, use 2 for quadratic, or 3 for cubic interpolation in the V direction.
            pub v_degree: std::num::NonZeroU32,
            /// Attempt to approximate rational curves (such as arcs) using a bezier.
            /// This will remove banding around interpolations between arcs and non-arcs.  It may produce errors in other scenarios
            /// Over time, this field won't be necessary.
            pub bez_approximate_rational: bool,
            /// This can be set to override the automatically determined topological base curve, which is usually the first section encountered.
            pub base_curve_index: Option<u32>,
            /// Tolerance
            pub tolerance: LengthUnit,
            /// Should this loft create a solid body or a surface?
            #[serde(default)]
            #[builder(default)]
            pub body_type: BodyType,
        }


        /// Closes a path, converting it to a 2D solid.
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ClosePath {
            /// Which path to close.
            pub path_id: Uuid,
        }

        /// Camera drag started.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CameraDragStart {
            /// The type of camera drag interaction.
            pub interaction: CameraDragInteractionType,
            /// The initial mouse position.
            pub window: Point2d,
        }

        /// Camera drag continued.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CameraDragMove {
            /// The type of camera drag interaction.
            pub interaction: CameraDragInteractionType,
            /// The current mouse position.
            pub window: Point2d,
            /// Logical timestamp. The client should increment this
            /// with every event in the current mouse drag. That way, if the
            /// events are being sent over an unordered channel, the API
            /// can ignore the older events.
            pub sequence: Option<u32>,
        }

        /// Camera drag ended
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CameraDragEnd {
            /// The type of camera drag interaction.
            pub interaction: CameraDragInteractionType,
            /// The final mouse position.
            pub window: Point2d,
        }

        /// Gets the default camera's camera settings
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraGetSettings {}

        /// Gets the default camera's view state
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraGetView {}

        /// Sets the default camera's view state
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraSetView {
            /// Camera view state
            pub view: CameraViewState,
        }

        /// Change what the default camera is looking at.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraLookAt {
            /// Where the camera is positioned
            pub vantage: Point3d,
            /// What the camera is looking at. Center of the camera's field of vision
            pub center: Point3d,
            /// Which way is "up", from the camera's point of view.
            pub up: Point3d,
            /// Logical timestamp. The client should increment this
            /// with every event in the current mouse drag. That way, if the
            /// events are being sent over an unordered channel, the API
            /// can ignore the older events.
            pub sequence: Option<u32>,
        }

        /// Change what the default camera is looking at.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraPerspectiveSettings {
            /// Where the camera is positioned
            pub vantage: Point3d,
            /// What the camera is looking at. Center of the camera's field of vision
            pub center: Point3d,
            /// Which way is "up", from the camera's point of view.
            pub up: Point3d,
            /// The field of view angle in the y direction, in degrees.
            pub fov_y: Option<f32>,
            /// The distance to the near clipping plane.
            pub z_near: Option<f32>,
            /// The distance to the far clipping plane.
            pub z_far: Option<f32>,
            /// Logical timestamp. The client should increment this
            /// with every event in the current mouse drag. That way, if the
            /// events are being sent over an unordered channel, the API
            /// can ignore the older events.
            pub sequence: Option<u32>,
        }

        /// Adjust zoom of the default camera.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraZoom {
            /// Move the camera forward along the vector it's looking at,
            /// by this magnitude.
            /// Basically, how much should the camera move forward by.
            pub magnitude: f32,
        }

        /// Export a sketch to a file.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Export2d {
            /// IDs of the entities to be exported.
            pub entity_ids: Vec<Uuid>,
            /// The file format to export to.
            pub format: OutputFormat2d,
        }

        /// Export the scene to a file.
        ///
        /// The response is a MsgPack-encoded message in a WebSocket binary frame.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Export3d {
            /// IDs of the entities to be exported. If this is empty, then all entities are exported.
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The file format to export to.
            #[builder(into)]
            pub format: Export3dFormat,
            /// KCL source to embed or use for native exports. Required for native KCL formats.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub kcl_source: Option<KclProject>,
            /// Optional compression of the complete binary MessagePack response. Defaults to uncompressed.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub compression: Option<crate::shared::CompressionType>,
        }

        /// Export the scene to a file.
        ///
        /// The response is a MsgPack-encoded message in a WebSocket binary frame.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Export {
            /// IDs of the entities to be exported. If this is empty, then all entities are exported.
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The file format to export to.
            pub format: OutputFormat3d,
            /// KCL source to embed in formats that support source metadata.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub kcl_source: Option<KclProject>,
        }

        /// What is this entity's parent?
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityGetParentId {
            /// ID of the entity being queried.
            pub entity_id: Uuid,
        }

        /// How many children does the entity have?
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityGetNumChildren {
            /// ID of the entity being queried.
            pub entity_id: Uuid,
        }

        /// What is the UUID of this entity's n-th child?
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityGetChildUuid {
            /// ID of the entity being queried.
            pub entity_id: Uuid,
            /// Index into the entity's list of children.
            pub child_index: u32,
        }

        /// What is this entity's child index within its parent
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityGetIndex {
            /// ID of the entity being queried.
            pub entity_id: Uuid,
        }

        /// What is this edge or face entity's primitive index within its parent body's edges or faces array respectively
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityGetPrimitiveIndex {
            /// ID of the entity being queried.
            pub entity_id: Uuid,
        }

        /// Attempts to delete children entity from an entity.
        /// Note that this API may change the body type of certain entities from Solid to Surface.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityDeleteChildren {
            /// ID of the entity being modified
            pub entity_id: Uuid,
            /// ID of the entity's child being deleted
            pub child_entity_ids: HashSet<Uuid>,
        }

        /// What are all UUIDs of this entity's children?
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityGetAllChildUuids {
            /// ID of the entity being queried.
            pub entity_id: Uuid,
        }

        /// What are all UUIDs of all the paths sketched on top of this entity?
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityGetSketchPaths {
            /// ID of the entity being queried.
            pub entity_id: Uuid,
        }

        /// What is the distance between these two entities?
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityGetDistance {
            /// ID of the first entity being queried.
            pub entity_id1: Uuid,
            /// ID of the second entity being queried.
            pub entity_id2: Uuid,
            /// Type of distance to be measured.
            pub distance_type: DistanceType,
        }

        /// What is the length of this edge?
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EdgeGetLength {
            /// ID of the edge being queried.
            pub edge_id: Uuid,
        }

        /// Create a pattern using this entity by specifying the transform for each desired repetition.
        /// Transformations are performed in the following order (first applied to last applied): scale, rotate, translate.
        /// With change reporting requested, ordinary solid copies can report their source
        /// body, face and edge identities. The report is omitted when that correspondence
        /// cannot be established.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityClone {
            /// ID of the entity being cloned.
            pub entity_id: Uuid,
        }

        /// Create a pattern using this entity by specifying the transform for each desired repetition.
        /// Transformations are performed in the following order (first applied to last applied): scale, rotate, translate.
        /// With change reporting requested, ordinary solid copies can report their source
        /// body, face and edge identities. The report is omitted when that correspondence
        /// cannot be established.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityLinearPatternTransform {
            /// ID of the entity being copied.
            pub entity_id: Uuid,
            /// How to transform each repeated solid.
            /// The 0th transform will create the first copy of the entity.
            /// The total number of (optional) repetitions equals the size of this list.
            #[serde(default)]
            #[builder(default)]
            pub transform: Vec<crate::shared::Transform>,
            /// Alternatively, you could set this key instead.
            /// If you want to use multiple transforms per item.
            /// If this is non-empty then the `transform` key must be empty, and vice-versa.
            #[serde(default)]
            #[builder(default)]
            pub transforms: Vec<Vec<crate::shared::Transform>>,
        }

        /// Create a linear pattern using this entity.
        /// With change reporting requested, ordinary solid copies can report their source
        /// body, face and edge identities. The report is omitted when that correspondence
        /// cannot be established.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityLinearPattern {
            /// ID of the entity being copied.
            pub entity_id: Uuid,
            /// Axis along which to make the copies.
            /// For Solid2d patterns, the z component is ignored.
            pub axis: Point3d<f64>,
            /// Number of repetitions to make.
            pub num_repetitions: u32,
            /// Spacing between repetitions.
            pub spacing: LengthUnit,
        }
        /// Create a circular pattern using this entity.
        /// With change reporting requested, ordinary solid copies can report their source
        /// body, face and edge identities. The report is omitted when that correspondence
        /// cannot be established.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityCircularPattern {
            /// ID of the entity being copied.
            pub entity_id: Uuid,
            /// Axis around which to make the copies.
            /// For Solid2d patterns, this is ignored.
            pub axis: Point3d<f64>,
            /// Point around which to make the copies.
            /// For Solid2d patterns, the z component is ignored.
            pub center: Point3d<LengthUnit>,
            /// Number of repetitions to make.
            pub num_repetitions: u32,
            /// Arc angle (in degrees) to place repetitions along.
            pub arc_degrees: f64,
            /// Whether or not to rotate the objects as they are copied.
            pub rotate_duplicates: bool,
        }

        /// Create a helix using the input cylinder and other specified parameters.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityMakeHelix {
            /// ID of the cylinder.
            pub cylinder_id: Uuid,
            /// Number of revolutions.
            pub revolutions: f64,
            /// Start angle.
            #[serde(default)]
            #[builder(default)]
            pub start_angle: Angle,
            /// Is the helix rotation clockwise?
            pub is_clockwise: bool,
            /// Length of the helix. If None, the length of the cylinder will be used instead.
            pub length: Option<LengthUnit>,
        }

        /// Create a helix using the specified parameters.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityMakeHelixFromParams {
            /// Radius of the helix.
            pub radius: LengthUnit,
            /// Length of the helix.
            pub length: LengthUnit,
            /// Number of revolutions.
            pub revolutions: f64,
            /// Start angle.
            #[serde(default)]
            #[builder(default)]
            pub start_angle: Angle,
            /// Is the helix rotation clockwise?
            pub is_clockwise: bool,
            /// Center of the helix at the base of the helix.
            pub center: Point3d<LengthUnit>,
            /// Axis of the helix. The helix will be created around and in the direction of this axis.
            pub axis: Point3d<f64>,
        }

        /// Create a helix using the specified parameters.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityMakeHelixFromEdge {
            /// Radius of the helix.
            pub radius: LengthUnit,
            /// Length of the helix. If None, the length of the edge will be used instead.
            pub length: Option<LengthUnit>,
            /// Number of revolutions.
            pub revolutions: f64,
            /// Start angle.
            #[serde(default)]
            #[builder(default)]
            pub start_angle: Angle,
            /// Is the helix rotation clockwise?
            pub is_clockwise: bool,
            /// Edge ID about which to make the helix (legacy API, for backwards compatibility).
            /// If both `edge_id` and `edge_reference` are provided, `edge_reference` takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub edge_id: Option<Uuid>,
            /// Edge reference about which to make the helix (new API).
            /// If both `edge_id` and `edge_reference` are provided, `edge_reference` takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub edge_reference: Option<EdgeSpecifier>,
        }

        /// Mirror the input entities over the specified axis, edge, or plane.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityMirrorAcross {
            /// ID of the mirror entities.
            pub ids: Vec<Uuid>,
            /// What to mirror across
            pub across: MirrorAcross,
        }


        /// Mirror the input entities over the specified axis.
        /// Deprecated; please use `EntityMirrorAcross`
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityMirror {
            /// ID of the mirror entities.
            pub ids: Vec<Uuid>,
            /// Axis to use as mirror.
            pub axis: Point3d<f64>,
            /// Point through which the mirror axis passes.
            pub point: Point3d<LengthUnit>,
        }

        /// Mirror the input entities over the specified edge.
        /// Deprecated; please use `EntityMirrorAcross`
        #[derive(
            Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityMirrorAcrossEdge {
            /// ID of the mirror entities.
            pub ids: Vec<Uuid>,
            /// The edge to use as the mirror axis (legacy API). Must be linear and lie in the plane of the solid.
            /// If both `edge_id` and `edge_reference` are provided, `edge_reference` takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub edge_id: Option<Uuid>,
            /// Edge reference to use as the mirror axis (new API).
            /// If both `edge_id` and `edge_reference` are provided, `edge_reference` takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub edge_reference: Option<EdgeSpecifier>,
        }

        /// Modifies the selection by simulating a "mouse click" at the given x,y window coordinate
        /// Returns ID of whatever was selected.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SelectWithPoint {
            /// Where in the window was selected
            pub selected_at_window: Point2d,
            /// What entity was selected?
            pub selection_type: SceneSelectionType,
        }

        /// Query the type of entity that was selected. E.g. if a face is selected the face id is
        /// returned, if an edge/vertex is selected then the face ids that uniquely define the edge/vertex are
        /// returned (typically two).
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct QueryEntityTypeWithPoint {
            /// Where in the window was selected
            pub selected_at_window: Point2d,
            /// What entity was selected?
            pub selection_type: SceneSelectionType,
        }

        /// Query the type of entity given its id. E.g. if a face is selected the face id is
        /// returned, if an edge/vertex is selected then the face ids that uniquely define the edge/vertex are
        /// returned (typically two).
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct QueryEntityType {
            /// The entity id to query
            pub entity_id: Uuid,
        }

        /// Adds one or more entities (by UUID) to the selection.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SelectAdd {
            /// Which entities to select
            pub entities: Vec<Uuid>,
        }

        /// Removes one or more entities (by UUID) from the selection.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SelectRemove {
            /// Which entities to unselect
            pub entities: Vec<Uuid>,
        }

        /// Removes all of the Objects in the scene
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SceneClearAll {}

        /// Replaces current selection with these entities (by UUID).
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SelectReplace {
            /// Which entities to select
            pub entities: Vec<Uuid>,
        }

        /// Changes the current highlighted entity to whichever one is at the given window coordinate.
        /// If there's no entity at this location, clears the highlight.
        #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct HighlightSetEntity {
            /// Coordinates of the window being clicked
            pub selected_at_window: Point2d,
            /// Logical timestamp. The client should increment this
            /// with every event in the current mouse drag. That way, if the
            /// events are being sent over an unordered channel, the API
            /// can ignore the older events.
            pub sequence: Option<u32>,
        }

        /// Changes the current highlighted entity to these entities.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct HighlightSetEntities {
            /// Highlight these entities.
            pub entities: Vec<Uuid>,
        }

        /// Create a new annotation
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct NewAnnotation {
            /// What should the annotation contain?
            pub options: AnnotationOptions,
            /// If true, any existing drawables within the obj will be replaced (the object will be reset)
            pub clobber: bool,
            /// What type of annotation to create.
            pub annotation_type: AnnotationType,
        }

        /// Update an annotation
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct UpdateAnnotation {
            /// Which annotation to update
            pub annotation_id: Uuid,
            /// If any of these fields are set, they will overwrite the previous options for the
            /// annotation.
            pub options: AnnotationOptions,
        }

        /// Changes visibility of scene-wide edge lines on brep solids
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EdgeLinesVisible {
            /// Whether or not the edge lines should be hidden.
            pub hidden: bool,
        }

        /// Hide or show an object
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ObjectVisible {
            /// Which object to change
            pub object_id: Uuid,
            /// Whether or not the object should be hidden.
            pub hidden: bool,
        }

        /// Query whether each object is hidden, preserving input order.
        /// Missing objects are reported as `no_such_object` in the response.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ObjectIsHidden {
            /// The IDs of the objects to query. Order and duplicates are preserved.
            /// An empty list returns an empty result.
            pub object_ids: Vec<Uuid>,
        }

        /// Bring an object to the front of the scene
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ObjectBringToFront {
            /// Which object to change
            pub object_id: Uuid,
        }

        /// Set the material properties of an object
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ObjectSetMaterialParamsPbr {
            /// Which object to change
            pub object_id: Uuid,
            /// Color of the new material
            pub color: Color,
            /// Metalness of the new material
            pub metalness: f32,
            /// Roughness of the new material
            pub roughness: f32,
            /// Ambient Occlusion of the new material
            pub ambient_occlusion: f32,
            /// Color of the backface
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub backface_color: Option<Color>,
        }

        /// Set the name of an object
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ObjectSetName {
            /// Which object to change
            pub object_id: Uuid,
            /// Name of the object. Using a zero-length name unsets the name.
            #[serde(default, skip_serializing_if = "String::is_empty")]
            pub name: String,
        }

        /// What type of entity is this?
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct GetEntityType {
            /// ID of the entity being queried.
            pub entity_id: Uuid,
        }

        /// Gets all faces which use the given edge.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetAllEdgeFaces {
            /// Which object is being queried.
            pub object_id: Uuid,
            /// Which edge you want the faces of.
            pub edge_id: Uuid,
        }

        /// Flips (reverses) a brep that is "inside-out".
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dFlip {
            /// Which object is being flipped.
            pub object_id: Uuid,
        }

        /// Flips (reverses) a face.  If the solid3d body type is "Solid",
        /// then body type will become non-manifold ("Surface").
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dFlipFace {
            /// Which object is being queried.
            pub object_id: Uuid,
            /// Which face you want to flip.
            pub face_id: Uuid,
        }

        /// Add a hole to a Solid2d object before extruding it.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid2dAddHole {
            /// Which object to add the hole to.
            pub object_id: Uuid,
            /// The id of the path to use as the inner profile (hole).
            pub hole_id: Uuid,
        }

        /// Gets all edges which are opposite the given edge, across all possible faces.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetAllOppositeEdges {
            /// Which object is being queried.
            pub object_id: Uuid,
            /// Which edge you want the opposites of.
            pub edge_id: Uuid,
            /// If given, only faces parallel to this vector will be considered.
            pub along_vector: Option<Point3d<f64>>,
        }

        /// Gets the edge opposite the given edge, along the given face.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetOppositeEdge {
            /// Which object is being queried.
            pub object_id: Uuid,
            /// Which edge you want the opposite of.
            pub edge_id: Uuid,
            /// Which face is used to figure out the opposite edge?
            pub face_id: Uuid,
        }

        /// Gets the next adjacent edge for the given edge, along the given face.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetNextAdjacentEdge {
            /// Which object is being queried.
            pub object_id: Uuid,
            /// Which edge you want the next edge of.
            pub edge_id: Uuid,
            /// Which face is used to figure out the opposite edge?
            pub face_id: Uuid,
        }

        /// Gets the previous adjacent edge for the given edge, along the given face.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetPrevAdjacentEdge {
            /// Which object is being queried.
            pub object_id: Uuid,
            /// Which edge you want the previous edge of.
            pub edge_id: Uuid,
            /// Which face is used to figure out the opposite edge?
            pub face_id: Uuid,
        }

        /// Gets the shared edge between these two faces if it exists
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetCommonEdge {
            /// Which object is being queried.
            pub object_id: Uuid,
            /// The faces being queried
            pub face_ids: [Uuid; 2]
        }

        /// Resolves edges against face groups without changing the model or selection.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dResolveEdges {
            /// The body that owns the queried faces.
            pub object_id: Uuid,
            /// Two groups select shared edges between distinct faces in each group.
            /// One group selects edges with exactly one trim on its faces and requires empty end groups.
            pub side_faces: Vec<Vec<Uuid>>,
            /// Each group must contain at least one face incident to an endpoint of the edge.
            /// With no groups, endpoints are unconstrained. An empty group has no matches.
            #[serde(default, skip_serializing_if = "Vec::is_empty")]
            #[builder(default)]
            pub end_faces: Vec<Vec<Uuid>>,
        }

        /// Selects face boundary edges, a closed rim or a single edge without changing the scene.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dResolveEdgeSelection {
            /// The body that owns the queried faces.
            pub object_id: Uuid,
            /// For rim or point selection, two groups of distinct adjacent faces.
            /// For a boundary selection, one group of faces with no end groups.
            pub side_faces: Vec<Vec<Uuid>>,
            /// Each group must contain a face incident to an endpoint of the edge.
            #[serde(default, skip_serializing_if = "Vec::is_empty")]
            #[builder(default)]
            pub end_faces: Vec<Vec<Uuid>>,
            /// Selection to apply after filtering by faces.
            pub selection: FilteredEdgeSelection,
        }

        /// Fillets the given edge with the specified radius.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dFilletEdge {
            /// Which object is being filletted.
            pub object_id: Uuid,
            /// Which edge you want to fillet.
            #[serde(default)]
            pub edge_id: Option<Uuid>,
            /// Which edges you want to fillet.
            #[serde(default)]
            #[builder(default)]
            pub edge_ids: Vec<Uuid>,
            /// A struct containing the information required to reference an edge.
            #[serde(default, skip_serializing_if = "Vec::is_empty")]
            #[builder(default)]
            pub edges_references: Vec<EdgeSpecifier>,
            /// The radius of the fillet. Measured in length (using the same units that the current sketch uses). Must be positive (i.e. greater than zero).
            pub radius: LengthUnit,
            /// The maximum acceptable surface gap computed between the filleted surfaces. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
            /// How to apply the cut.
            #[serde(default)]
            #[builder(default)]
            pub cut_type: CutType,
            /// Which cutting algorithm to use.
            #[serde(default)]
            #[builder(default)]
            pub strategy: CutStrategy,
            /// What IDs should the resulting faces have?
            /// If you've only passed one edge ID, its ID will
            /// be the command ID used to send this command, and this
            /// field should be empty.
            /// If you've passed `n` IDs (to fillet `n` edges), then
            /// this should be length `n-1`, and the first edge will use
            /// the command ID used to send this command.
            #[serde(default)]
            #[builder(default)]
            pub extra_face_ids: Vec<Uuid>,
            /// If true, use the legacy CSG algorithm.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub use_legacy: bool,
            /// Which version of the edge cut algorithm to use.
            #[serde(default, skip_serializing_if = "EdgeCutVersion::is_default")]
            #[builder(default)]
            pub version: EdgeCutVersion,
        }

        /// Cut the list of edge references with the given cut parameters
        /// With change reporting requested, a modern rolling-ball chamfer or fillet can
        /// report surviving and generated faces. Each generated face cites the actual
        /// source edge, including edges reached by tangent chaining. The report is omitted
        /// when correspondence is unavailable, including on legacy or CSG fallback paths.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dCutEdgeReferences {
            /// Which object is being cut.
            pub object_id: Uuid,
            /// A struct containing the information required to reference an edge.
            #[serde(default)]
            #[builder(default)]
            pub edges_references: Vec<EdgeSpecifier>,
            /// The cut type and information required to perform the cut.
            pub cut_type: CutTypeV2,
            /// The maximum acceptable surface gap computed between the cut surfaces. Must be
            /// positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
            /// Which cutting algorithm to use.
            #[serde(default)]
            #[builder(default)]
            pub strategy: CutStrategy,
            /// What IDs should the resulting faces have?
            /// If you've only passed one edge ID, its ID will
            /// be the command ID used to send this command, and this
            /// field should be empty.
            /// If you've passed `n` IDs (to cut `n` edges), then
            /// this should be length `n-1`, and the first edge will use
            /// the command ID used to send this command.
            #[serde(default)]
            #[builder(default)]
            pub extra_face_ids: Vec<Uuid>,
            /// If true, use the legacy CSG algorithm.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub use_legacy: bool,
            /// Which version of the edge cut algorithm to use.
            #[serde(default, skip_serializing_if = "EdgeCutVersion::is_default")]
            #[builder(default)]
            pub version: EdgeCutVersion,
            /// If true, also cut edges that are tangent to the selected edges.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub tangent_chain: bool,
        }

        /// Cut the list of given edges with the given cut parameters.
        /// With change reporting requested, a modern rolling-ball chamfer or fillet can
        /// report surviving and generated faces. Each generated face cites the actual
        /// source edge, including edges reached by tangent chaining. The report is omitted
        /// when correspondence is unavailable, including on legacy or CSG fallback paths.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dCutEdges {
            /// Which object is being cut.
            pub object_id: Uuid,
            /// Which edges you want to cut.
            #[serde(default)]
            #[builder(default)]
            pub edge_ids: Vec<Uuid>,
            /// The cut type and information required to perform the cut.
            pub cut_type: CutTypeV2,
            /// The maximum acceptable surface gap computed between the cut surfaces. Must be
            /// positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
            /// Which cutting algorithm to use.
            #[serde(default)]
            #[builder(default)]
            pub strategy: CutStrategy,
            /// What IDs should the resulting faces have?
            /// If you've only passed one edge ID, its ID will
            /// be the command ID used to send this command, and this
            /// field should be empty.
            /// If you've passed `n` IDs (to cut `n` edges), then
            /// this should be length `n-1`, and the first edge will use
            /// the command ID used to send this command.
            #[serde(default)]
            #[builder(default)]
            pub extra_face_ids: Vec<Uuid>,
            /// If true, use the legacy CSG algorithm.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub use_legacy: bool,
            /// Which version of the edge cut algorithm to use.
            #[serde(default, skip_serializing_if = "EdgeCutVersion::is_default")]
            #[builder(default)]
            pub version: EdgeCutVersion,
            /// If true, also cut edges that are tangent to the selected edges.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub tangent_chain: bool,
        }

        /// Determines whether a brep face is planar and returns its surface-local planar axes if so
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct FaceIsPlanar {
            /// Which face is being queried.
            pub object_id: Uuid,
        }

        /// Determines a position on a brep face evaluated by parameters u,v
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct FaceGetPosition {
            /// Which face is being queried.
            pub object_id: Uuid,

            /// The 2D parameter-space u,v position to evaluate the surface at
            pub uv: Point2d<f64>,
        }

        ///Obtains the surface "center of mass"
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct FaceGetCenter {
            /// Which face is being queried.
            pub object_id: Uuid,
        }

        /// Determines the gradient (dFdu, dFdv) + normal vector on a brep face evaluated by parameters u,v
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct FaceGetGradient {
            /// Which face is being queried.
            pub object_id: Uuid,

            /// The 2D parameter-space u,v position to evaluate the surface at
            pub uv: Point2d<f64>,
        }

        /// Send object to front or back.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SendObject {
            /// Which object is being changed.
            pub object_id: Uuid,
            /// Bring to front = true, send to back = false.
            pub front: bool,
        }
        /// Set opacity of the entity.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntitySetOpacity {
            /// Which entity is being changed.
            pub entity_id: Uuid,
            /// How transparent should it be?
            /// 0 or lower is totally transparent.
            /// 1 or greater is totally opaque.
            pub opacity: f32,
        }

        /// Fade entity in or out.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EntityFade {
            /// Which entity is being changed.
            pub entity_id: Uuid,
            /// Fade in = true, fade out = false.
            pub fade_in: bool,
            /// How many seconds the animation should take.
            #[serde(default = "default_animation_seconds")]
            #[builder(default = default_animation_seconds())]
            pub duration_seconds: f64,
        }

        /// Make a new plane
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct MakePlane {
            /// Origin of the plane
            pub origin: Point3d<LengthUnit>,
            /// What should the plane's X axis be?
            pub x_axis: Point3d<f64>,
            /// What should the plane's Y axis be?
            pub y_axis: Point3d<f64>,
            /// What should the plane's span/extent?
            /// When rendered visually, this is both the
            /// width and height along X and Y axis respectively.
            pub size: LengthUnit,
            /// If true, any existing drawables within the obj will be replaced (the object will be reset)
            pub clobber: bool,
            /// If true, the plane will be created but hidden initially.
            pub hide: Option<bool>,
        }

        /// Set the color of a plane.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PlaneSetColor {
            /// Which plane is being changed.
            pub plane_id: Uuid,
            /// What color it should be.
            pub color: Color,
        }

        /// Set the current tool.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetTool {
            /// What tool should be active.
            pub tool: SceneToolType,
        }

        /// Send a mouse move event
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct MouseMove {
            /// Where the mouse is
            pub window: Point2d,
            /// Logical timestamp. The client should increment this
            /// with every event in the current mouse drag. That way, if the
            /// events are being sent over an unordered channel, the API
            /// can ignore the older events.
            pub sequence: Option<u32>,
        }

        /// Send a mouse click event
        /// Updates modified/selected entities.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct MouseClick {
            /// Where the mouse is
            pub window: Point2d,
        }

        /// Disable sketch mode.
        /// If you are sketching on a face, be sure to not disable sketch mode until you have extruded.
        /// Otherwise, your object will not be fused with the face.
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SketchModeDisable {}

        /// Get the plane for sketch mode.
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct GetSketchModePlane {}

        /// Get the plane for sketch mode.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CurveSetConstraint {
            /// Which curve to constrain.
            pub object_id: Uuid,
            /// Which constraint to apply.
            pub constraint_bound: PathComponentConstraintBound,
            /// What part of the curve should be constrained.
            pub constraint_type: PathComponentConstraintType,
        }

        /// Sketch on some entity (e.g. a plane, a face).
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EnableSketchMode {
            /// Which entity to sketch on.
            pub entity_id: Uuid,
            /// Should the camera use orthographic projection?
            /// In other words, should an object's size in the rendered image stay constant regardless of its distance from the camera.
            pub ortho: bool,
            /// Should we animate or snap for the camera transition?
            pub animated: bool,
            /// Should the camera move at all?
            pub adjust_camera: bool,
            /// If provided, ensures that the normal of the sketch plane must be aligned with this supplied normal
            /// (otherwise the camera position will be used to infer the normal to point towards the viewer)
            pub planar_normal: Option<Point3d<f64>>,
        }

        /// Set the background color of the scene.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetBackgroundColor {
            /// The color to set the background to.
            pub color: Color,
        }

        /// Set the properties of the tool lines for the scene.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetCurrentToolProperties {
            /// The color to set the tool line to.
            pub color: Option<Color>,
        }

        /// Set the default system properties used when a specific property isn't set.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetDefaultSystemProperties {
            /// The default tolerance values.
            #[serde(default)]
            pub tolerance: Option<Tolerance>,
            /// The default system color.
            #[serde(default)]
            pub color: Option<Color>,
            /// The default color to use for all backfaces
            #[serde(default)]
            pub backface_color: Option<Color>,
            /// The default color to use for highlight
            #[serde(default)]
            pub highlight_color: Option<Color>,
            /// The default color to use for selection
            #[serde(default)]
            pub selection_color: Option<Color>,
            /// The default color to use for the edges of 3D bodies.
            #[serde(default)]
            pub edge_3d_color: Option<Color>,
        }

        /// Get type of the given curve.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CurveGetType {
            /// Which curve to query.
            pub curve_id: Uuid,
        }

        /// Get control points of the given curve.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CurveGetControlPoints {
            /// Which curve to query.
            pub curve_id: Uuid,
        }

        /// Project an entity on to a plane.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ProjectEntityToPlane {
            /// Which entity to project (vertex or edge). Legacy; if both `entity_id` and `entity_reference` are provided, `entity_reference` takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub entity_id: Option<Uuid>,
            /// Entity reference (e.g. edge by side_faces, vertex, face) to project. If both `entity_id` and `entity_reference` are provided, `entity_reference` takes precedence.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub entity_reference: Option<EntityReference>,
            /// Which plane to project the entity onto.
            pub plane_id: Uuid,
            /// If true: the projected points are returned in the plane_id's coordinate system,
            /// else: the projected points are returned in the world coordinate system.
            pub use_plane_coords: bool,
        }

        /// Project a list of points on to a plane.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ProjectPointsToPlane {
            /// The id of the plane used for the projection.
            pub plane_id: Uuid,
            /// The list of points that will be projected.
            pub points: Vec<Point3d<f64>>,
            /// If true: the projected points are returned in the plane_id's coordinate sysetm.
            /// else: the projected points are returned in the world coordinate system.
            pub use_plane_coords: bool,
        }

        /// Compute an orthographic projection of one body without creating scene entities.
        ///
        /// The engine computes silhouettes and visibility; the client owns drawing layout,
        /// styling, picking, and conversion of source topology into KCL references.
        /// Returned lengths are in millimeters, independent of the session's length unit.
        /// The viewer is on the positive `frame.x_axis × frame.y_axis` side looking
        /// along the negative normal.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ComputeOrthographicProjection {
            /// UUID of the BREP body to project. Other scene bodies do not occlude it.
            pub object_id: Uuid,
            /// Model-space projection frame. Sheet placement and drawing scale are client concerns.
            pub frame: PlanarFrame,
            /// Hidden-line inclusion mode. If omitted, hidden curves are included.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub hidden_lines: Option<ProjectionHiddenLineMode>,
            /// Silhouette sampling resolution. Must be at least 2; defaults to 19.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[schemars(range(min = 2))]
            pub resolution: Option<u32>,
            /// Positive finite geometric tolerance in millimeters. Defaults to 0.00001.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub tolerance: Option<f64>,
        }

        /// Enum containing the variety of image formats snapshots may be exported to.
        #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema, FromStr, Display)]
        #[serde(rename_all = "snake_case")]
        #[display(style = "snake_case")]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(feature = "python", pyo3::pyclass(from_py_object), pyo3_stub_gen::derive::gen_stub_pyclass_enum)]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub enum ImageFormat {
            /// .png format
            Png,
            /// .jpeg format
            Jpeg,
        }

        /// Take a snapshot of the current view.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct TakeSnapshot {
            /// What image format to return.
            pub format: ImageFormat,
        }

        /// Add a gizmo showing the axes.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct MakeAxesGizmo {
            /// If true, axes gizmo will be placed in the corner of the screen.
            /// If false, it will be placed at the origin of the scene.
            pub gizmo_mode: bool,
            /// If true, any existing drawables within the obj will be replaced (the object will be reset)
            pub clobber: bool,
        }

        /// Query the given path.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PathGetInfo {
            /// Which path to query
            pub path_id: Uuid,
        }

        /// Obtain curve ids for vertex ids
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PathGetCurveUuidsForVertices {
            /// Which path to query
            pub path_id: Uuid,

            /// IDs of the vertices for which to obtain curve ids from
            pub vertex_ids: Vec<Uuid>,
        }

        /// Obtain curve id by index
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PathGetCurveUuid {
            /// Which path to query
            pub path_id: Uuid,

            /// IDs of the vertices for which to obtain curve ids from
            pub index: u32,
        }

        /// Obtain vertex ids for a path
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PathGetVertexUuids {
            /// Which path to query
            pub path_id: Uuid,
        }

        /// Obtain the sketch target id (if the path was drawn in sketchmode) for a path
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PathGetSketchTargetUuid {
            /// Which path to query
            pub path_id: Uuid,
        }

        /// Start dragging the mouse.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct HandleMouseDragStart {
            /// The mouse position.
            pub window: Point2d,
        }

        /// Continue dragging the mouse.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct HandleMouseDragMove {
            /// The mouse position.
            pub window: Point2d,
            /// Logical timestamp. The client should increment this
            /// with every event in the current mouse drag. That way, if the
            /// events are being sent over an unordered channel, the API
            /// can ignore the older events.
            pub sequence: Option<u32>,
        }

        /// Stop dragging the mouse.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct HandleMouseDragEnd {
            /// The mouse position.
            pub window: Point2d,
        }

        /// Remove scene objects.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct RemoveSceneObjects {
            /// Objects to remove.
            pub object_ids: HashSet<Uuid>,
        }

        /// Utility method. Performs both a ray cast and projection to plane-local coordinates.
        /// Returns the plane coordinates for the given window coordinates.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PlaneIntersectAndProject {
            /// The plane you're intersecting against.
            pub plane_id: Uuid,
            /// Window coordinates where the ray cast should be aimed.
            pub window: Point2d,
        }

        /// Find the start and end of a curve.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CurveGetEndPoints {
            /// ID of the curve being queried.
            pub curve_id: Uuid,
        }

        /// Reconfigure the stream.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ReconfigureStream {
            /// Width of the stream.
            pub width: u32,
            /// Height of the stream.
            pub height: u32,
            /// Frames per second.
            pub fps: u32,
            /// Video feed's constant bitrate (CBR)
            #[serde(default)]
            pub bitrate: Option<u32>,
        }

        /// Import CAD files to the current scene.
        ///
        /// Send a request containing binary file data as a MsgPack-encoded message in a WebSocket binary frame.
        ///
        /// Note: These imports are non-editable. In the future we may expose a proprietary-to-KCL function
        /// to resolve this. The main intention today is to use imports as design references.
        ///
        #[derive(Debug, Eq, PartialEq, Clone, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ImportFiles {
            /// Files to import.
            pub files: Vec<super::ImportFile>,
            /// Input file format.
            pub format: crate::format::InputFormat3d,
        }

        /// Set the units of the scene.
        /// For all following commands, the units will be interpreted as the given units.
        /// Any previously executed commands will not be affected or have their units changed.
        /// They will remain in the units they were originally executed in.
        /// If not set, engine units default to mm.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetSceneUnits {
            /// Which units the scene uses.
            pub unit: units::UnitLength,
        }

        /// Get the mass of entities in the scene or the default scene.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Mass {
            /// IDs of the entities to get the mass of. If this is empty, then the default scene is included in
            /// the mass.
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The material density.
            pub material_density: f64,
            /// The material density unit.
            pub material_density_unit: units::UnitDensity,
            /// The output unit for the mass.
            pub output_unit: units::UnitMass,
        }

        /// Get the density of entities in the scene or the default scene.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Density {
            /// IDs of the entities to get the density of. If this is empty, then the default scene is included in
            /// the density.
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The material mass.
            pub material_mass: f64,
            /// The material mass unit.
            pub material_mass_unit: units::UnitMass,
            /// The output unit for the density.
            pub output_unit: units::UnitDensity,
        }

        /// Get the volume of entities in the scene or the default scene.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Volume {
            /// IDs of the entities to get the volume of. If this is empty, then the default scene is included in
            /// the volume.
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The output unit for the volume.
            pub output_unit: units::UnitVolume,
        }

        /// Get the center of mass of entities in the scene or the default scene.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CenterOfMass {
            /// IDs of the entities to get the center of mass of. If this is empty, then the default scene is included in
            /// the center of mass.
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The output unit for the center of mass.
            pub output_unit: units::UnitLength,
        }

        /// Get the surface area of entities in the scene or the default scene.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SurfaceArea {
            /// IDs of the entities to get the surface area of. If this is empty, then the default scene is included in
            /// the surface area.
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The output unit for the surface area.
            pub output_unit: units::UnitArea,
        }

        /// Get mass, density, volume, center of mass, surface area, and bounding box together.
        /// Equivalent to querying each property separately for the same entities, while allowing
        /// the engine to share the intermediate geometry used by the calculations.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PhysicalProperties {
            /// IDs of the entities to query. If empty, query the default scene, as with the
            /// individual property commands.
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The material density used to calculate mass.
            pub material_density: f64,
            /// The material density unit.
            pub material_density_unit: units::UnitDensity,
            /// The material mass used to calculate density, independently of the calculated mass.
            pub material_mass: f64,
            /// The material mass unit.
            pub material_mass_unit: units::UnitMass,
            /// The output unit for mass.
            pub mass_output_unit: units::UnitMass,
            /// The output unit for density.
            pub density_output_unit: units::UnitDensity,
            /// The output unit for volume.
            pub volume_output_unit: units::UnitVolume,
            /// The output unit for center of mass.
            pub center_of_mass_output_unit: units::UnitLength,
            /// The output unit for surface area.
            pub surface_area_output_unit: units::UnitArea,
            /// The output unit for the bounding box's dimensions.
            pub bounding_box_output_unit: units::UnitLength,
        }

        /// Focus the default camera upon an object in the scene.
        #[derive(
            Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraFocusOn {
            /// UUID of object to focus on.
            pub uuid: Uuid,
        }
        /// When you select some entity with the current tool, what should happen to the entity?
        #[derive(
            Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetSelectionType {
            /// What type of selection should occur when you select something?
            pub selection_type: SceneSelectionType,
        }

        /// What kind of entities can be selected?
        #[derive(
            Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetSelectionFilter {
            /// If vector is empty, clear all filters.
            /// If vector is non-empty, only the given entity types will be selectable.
            pub filter: Vec<EntityType>,
        }

        /// Get the ids of a given entity type.
        #[derive(
            Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SceneGetEntityIds {
            /// The entity types to be queried.
            pub filter: Vec<EntityType>,
            /// Skip the first n returned ids. If multiple filters are provided, this skip will
            /// apply to each filter individually.
            pub skip: u32,
            /// Take n ids after any ids skipped. This value must be greater than zero and not
            /// exceed 1000. If multiple filters are provided, this take will apply to each filter
            /// individually. If there are fewer than `take` items of the provided filter type then the
            /// returned list's length will be the smaller value.
            #[schemars(range(min = 1, max = 1000))]
            pub take: u32,
        }

        /// Use orthographic projection.
        #[derive(
            Clone, Debug, Default, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraSetOrthographic {}

        /// Use perspective projection.
        #[derive(
            Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraSetPerspective {
            /// If this is not given, use the same parameters as last time the perspective camera was used.
            pub parameters: Option<PerspectiveCameraParameters>,
        }

        ///Updates the camera to center to the center of the current selection
        ///(or the origin if nothing is selected)
        #[derive(
            Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraCenterToSelection {
            /// Dictates whether or not the camera position should be adjusted during this operation
            /// If no movement is requested, the camera will orbit around the new center from its current position
            #[serde(default)]
            #[builder(default)]
            pub camera_movement: CameraMovement,
        }

        ///Updates the camera to center to the center of the current scene's bounds
        #[derive(
            Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct DefaultCameraCenterToScene {
            /// Dictates whether or not the camera position should be adjusted during this operation
            /// If no movement is requested, the camera will orbit around the new center from its current position
            #[serde(default)]
            #[builder(default)]
            pub camera_movement: CameraMovement,
        }

        /// Fit the view to the specified object(s).
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ZoomToFit {
            /// Which objects to fit camera to; if empty, fit to all non-default objects. Defaults to empty vector.
            #[serde(default)]
            #[builder(default)]
            pub object_ids: Vec<Uuid>,
            /// How much to pad the view frame by, as a fraction of the object(s) bounding box size.
            /// Negative padding will crop the view of the object proportionally.
            /// e.g. padding = 0.2 means the view will span 120% of the object(s) bounding box,
            /// and padding = -0.2 means the view will span 80% of the object(s) bounding box.
            #[serde(default)]
            #[builder(default)]
            pub padding: f32,
            /// Whether or not to animate the camera movement.
            #[serde(default)]
            #[builder(default)]
            pub animated: bool,
        }

        /// Looks along the normal of the specified face (if it is planar!), and fits the view to it.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct OrientToFace {
            /// Which face to orient camera to. If the face is not planar, no action will occur.
            pub face_id: Uuid,
            /// How much to pad the view frame by, as a fraction of the face bounding box size.
            /// Negative padding will crop the view of the face proportionally.
            /// e.g. padding = 0.2 means the view will span 120% of the face bounding box,
            /// and padding = -0.2 means the view will span 80% of the face bounding box.
            #[serde(default)]
            #[builder(default)]
            pub padding: f32,
            /// Whether or not to animate the camera movement. (Animation is currently not supported.)
            #[serde(default)]
            #[builder(default)]
            pub animated: bool,
        }

        /// Fit the view to the scene with an isometric view.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ViewIsometric {
            /// How much to pad the view frame by, as a fraction of the object(s) bounding box size.
            /// Negative padding will crop the view of the object proportionally.
            /// e.g. padding = 0.2 means the view will span 120% of the object(s) bounding box,
            /// and padding = -0.2 means the view will span 80% of the object(s) bounding box.
            #[serde(default)]
            #[builder(default)]
            pub padding: f32,
        }

        /// Get a concise description of all of an extrusion's faces.
        #[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetExtrusionFaceInfo {
            /// The Solid3d object whose extrusion is being queried.
            pub object_id: Uuid,
            /// Any edge that lies on the extrusion base path.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub edge_id: Option<Uuid>,
        }

        /// Get a concise description of all of solids edges.
        #[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct Solid3dGetAdjacencyInfo {
            /// The Solid3d object whose info is being queried.
            pub object_id: Uuid,
            /// Any edge that lies on the extrusion base path.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub edge_id: Option<Uuid>,
        }


        /// Clear the selection
        #[derive(Clone, Debug, Default, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SelectClear {}

        /// Set the selection to exactly these entities (replaces previous selection).
        /// Empty array clears the selection.
        #[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SelectEntity {
            /// Which entities to select (face-based references for edges/vertices, face_id for faces)
            pub entities: Vec<EntityReference>,
        }

        /// Find all IDs of selected entities
        #[derive(Clone, Debug, Default, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SelectGet {}

        /// Get the number of objects in the scene
        #[derive(
            Clone, Debug, Default, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct GetNumObjects {}

        ///Set the transform of an object.
        #[derive(
            Clone, Debug, Deserialize, PartialEq, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetObjectTransform
        {
            /// Id of the object whose transform is to be set.
            pub object_id: Uuid,
            /// List of transforms to be applied to the object.
            pub transforms: Vec<ComponentTransform>,
        }

        /// Given a set of overlapping solids, create a new single solid.
        ///
        /// Most successful unions come from solids who's faces do not overlap
        /// aka non-coplanar.
        ///
        /// Failure cases:
        /// * A common failure is unsupported coincident faces try to be unioned.
        ///
        /// Warning cases:
        /// * When an element of the set doesn't overlap.
        ///
        /// Notable behaviors:
        /// * What appear to be coincident points will succeed and not give a "no overlap" warning, even if they're not.
        /// * Elements' top or bottom faces may not combine into one new face, which can seem like the union failed. You can tell they succeeded from side faces not extending into the original solids.
        /// * When exporting to STEP, if the above behavior is observed, will merged the faces.
        ///
        /// With change reporting requested, the non-legacy algorithm can report face lineage
        /// for two distinct inputs, including coplanar faces that merge into one face.
        /// The report is omitted if the operation cannot establish that lineage.
        #[derive(
            Clone, Debug, Deserialize, PartialEq, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct BooleanUnion
        {
            /// Which solids to union together.
            /// Cannot be empty.
            pub solid_ids: Vec<Uuid>,
            /// If true, non-contiguous bodies in the result will be returned as separate objects
            #[serde(default)]
            #[builder(default)]
            pub separate_bodies: bool,
            /// If true, use the legacy CSG algorithm.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub use_legacy: bool,
            /// The maximum acceptable surface gap computed between the joined solids. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
        }

        /// Create a new solid from intersecting several other solids.
        /// In other words, the part of the input solids where they all overlap will be the output solid.
        #[derive(
            Clone, Debug, Deserialize, PartialEq, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct BooleanIntersection
        {
            /// Which solids to intersect together
            pub solid_ids: Vec<Uuid>,
            /// If true, non-contiguous bodies in the result will be returned as separate objects
            #[serde(default)]
            #[builder(default)]
            pub separate_bodies: bool,
            /// If true, use the legacy CSG algorithm.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub use_legacy: bool,
            /// The maximum acceptable surface gap computed between the joined solids. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
        }

        /// Given a target solid, subtract a set of "tool solids" to create a new solid.
        ///
        /// Most successful subtracts come from solids who's faces do not overlap
        /// aka non-coplanar.
        ///
        /// Prefer one `tool` over multiple when calling this feature.
        ///
        /// Failure cases:
        /// * A common failure is unsupported coplanar faces try to be unioned.
        ///
        /// Warning cases:
        ///
        /// Notable behaviors:
        /// If two tools occupy the same vertical range and overlap, like two cubes of the same height,
        /// the subtract of the first will cause the second tool to fail because the first leaves behind
        /// coplanar faces, causing an aforementioned failure case.
        ///
        /// Unlike `boolean_union`, if one tool in the set overlaps, any OTHER tool in the set
        /// that doesn't WILL NOT signal a non-overlap warning.
        ///
        /// With change reporting requested, the non-legacy algorithm can report face lineage
        /// for one target and one or more tools, with or without body separation.
        /// For multiple tools, the report describes the changes from the original input
        /// faces to the final result, including any detached bodies from earlier cuts.
        /// The report is omitted if the operation cannot establish that lineage.
        #[derive(
            Clone, Debug, Deserialize, PartialEq, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct BooleanSubtract
        {
            /// Geometry to cut out from.
            pub target_ids: Vec<Uuid>,
            /// Will be cut out from the 'target'.
            pub tool_ids: Vec<Uuid>,
            /// If true, non-contiguous bodies in the result will be returned as separate objects
            #[serde(default)]
            #[builder(default)]
            pub separate_bodies: bool,
            /// If true, use the legacy CSG algorithm.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub use_legacy: bool,
            /// The maximum acceptable surface gap computed between the target and the solids cut out from it. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
        }

        /// Create a new non-manifold body by intersecting all the input bodies, cutting and splitting all the faces at the intersection boundaries.
        /// With change reporting requested, the non-legacy algorithm can report face lineage
        /// for one target and one explicit tool, with or without body separation.
        /// The report is omitted if lineage cannot be established, including when a retained
        /// tool gains or loses faces.
        #[derive(
            Clone, Debug, Deserialize, PartialEq, JsonSchema, Serialize, ModelingCmdVariant,
            Builder
        )]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct BooleanImprint
        {
            /// Which target input bodies to intersect. Inputs with non-solid body types are permitted
            #[serde(alias = "target_ids")]
            pub body_ids: Vec<Uuid>,
            ///If provided, only these bodies will be used to intersect with the target bodies in body_ids,
            ///Otherwise, all bodies in body_ids will be intersected with themselves.
            #[serde(default)]
            pub tool_ids: Option<Vec<Uuid>>,
            /// If true, target bodies will be separated into multiple objects at their intersection boundaries.
            #[serde(default)]
            #[builder(default)]
            pub separate_bodies: bool,
            /// If true, use the legacy CSG algorithm.
            #[serde(default, skip_serializing_if = "super::is_false")]
            #[builder(default)]
            pub use_legacy: bool,
            /// If true, the provided tool bodies will not be modified
            #[serde(default)]
            #[builder(default)]
            pub keep_tools: bool,
            /// The maximum acceptable surface gap between the intersected bodies. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
        }

        /// Make a new path by offsetting an object by a given distance.
        /// The new path's ID will be the ID of this command.
        #[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct MakeOffsetPath {
            /// The object that will be offset (can be a path, sketch, or a solid)
            pub object_id: Uuid,
            /// If the object is a solid, this is the ID of the face to base the offset on.
            /// If given, and `object_id` refers to a solid, then this face on the solid will be offset.
            /// If given but `object_id` doesn't refer to a solid, responds with an error.
            /// If not given, then `object_id` itself will be offset directly.
            #[serde(default)]
            pub face_id: Option<Uuid>,
            /// The distance to offset the path (positive for outset, negative for inset)
            pub offset: LengthUnit,
        }

        /// Add a hole to a closed path by offsetting it a uniform distance inward.
        #[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct AddHoleFromOffset {
            /// The closed path to add a hole to.
            pub object_id: Uuid,
            /// The distance to offset the path (positive for outset, negative for inset)
            pub offset: LengthUnit,
        }

        /// Align the grid with a plane or a planar face.
        #[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema, Serialize, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetGridReferencePlane {
            /// The grid to be moved.
            pub grid_id: Uuid,
            /// The plane or face that the grid will be aligned to.
            /// If a face, it must be planar to succeed.
            pub reference_id: Uuid,
        }

        /// Set the scale of the grid lines in the video feed.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetGridScale {
            /// Distance between grid lines represents this much distance.
            pub value: f32,
            /// Which units the `value` field uses.
            pub units: units::UnitLength,
        }

        /// Set the grid lines to auto scale. The grid will get larger the further you zoom out,
        /// and smaller the more you zoom in.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetGridAutoScale {
        }

        /// Render transparent surfaces more accurately, but this might make rendering slower.
        /// Because it can interfere with runtime performance, it defaults to false.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetOrderIndependentTransparency {
            /// Enables or disables OIT.
            /// If not given, toggles it.
            pub enabled: Option<bool>,
        }

        /// Create a region bounded by the intersection of various paths.
        /// The region should have an ID taken from the ID of the
        /// 'CreateRegion' modeling command.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CreateRegion {
            /// Which sketch object to create the region from.
            pub object_id: Uuid,
            /// First segment to follow to find the region.
            pub segment: Uuid,
            /// Second segment to follow to find the region.
            /// Intersects the first segment.
            pub intersection_segment: Uuid,
            /// At which intersection between `segment` and `intersection_segment`
            /// should we stop following the `segment` and start following `intersection_segment`?
            /// Defaults to -1, which means the last intersection.
            #[serde(default = "super::negative_one")]
            #[builder(default = super::negative_one())]
            pub intersection_index: i32,
            /// By default, curve counterclockwise at intersections.
            /// If this is true, instead curve clockwise.
            #[serde(default)]
            #[builder(default)]
            pub curve_clockwise: bool,
            /// Which version of the Region endpoint to call.
            #[serde(default, skip_serializing_if = "RegionVersion::is_zero")]
            #[builder(default)]
            pub version: RegionVersion,
        }

        /// Enable or disable graphics.
        /// Warning: enabling graphics slows down the engine.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ToggleGraphics {
            /// Should graphics be enabled?
            pub graphics_enabled: bool,
        }

        /// Create a planar surface bounded by the connection of various paths and curves.
        /// 'CreatePlanarSurface' modeling command.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CreatePlanarSurface {
            /// Which curves to create the planar surface(s) from.
            /// Curves must be provided in the order they are connected to each other
            /// They must form a closed loop, either by themselves or in a group
            pub curve_ids: Vec<Uuid>,
            /// Tolerance for the planar surface creation. Must be positive (i.e. greater than zero).
            pub tolerance: LengthUnit,
           }

        /// Finds a suitable set of arguments that can be passed to CreateRegion to resolve this very region.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct RegionGetResolvableIntersectionInfo {
            /// Which region to resolve
            pub region_id: Uuid,
        }

        /// Create a region with a query point.
        /// The region should have an ID taken from the ID of the
        /// 'CreateRegionFromQueryPoint' modeling command.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct CreateRegionFromQueryPoint {
            /// Which sketch object to create the region from.
            pub object_id: Uuid,

            /// The query point (in the same coordinates as the sketch itself)
            /// if a possible sketch region contains this point, then that region will be created
            pub query_point: Point2d<LengthUnit>,
            /// Which version of the Region endpoint to call.
            #[serde(default, skip_serializing_if = "RegionVersion::is_zero")]
            #[builder(default)]
            pub version: RegionVersion,
        }

        /// Finds a suitable point inside the region for calling such that CreateRegionFromQueryPoint will generate an identical region.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct RegionGetQueryPoint {
            /// Which region to search within
            pub region_id: Uuid,
        }

        /// The user clicked on a point in the window,
        /// returns the region the user clicked on, if any.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SelectRegionFromPoint {
            /// Where in the window was selected
            pub selected_at_window: Point2d,
        }

        /// Get the smallest box that could contain the given parts.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct BoundingBox {
            /// IDs of the entities to be included in the box.
            /// If this is empty, then all entities are included (the entire scene).
            #[builder(default)]
            pub entity_ids: Vec<Uuid>,
            /// The output unit for the box's dimensions. Defaults to millimeters.
            #[builder(default = mm())]
            #[serde(default = "mm")]
            pub output_unit: units::UnitLength,
        }

        ///Offset a surface by a given distance.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct OffsetSurface {
            /// The surface to offset.
            pub surface_id: Uuid,
            /// The distance to offset the surface by.
            pub distance: LengthUnit,
            /// Flip the newly created face.
            pub flip: bool,
        }

        /// Tell the engine you're beginning execution,
        /// and will be sending many API calls shortly.
        /// The engine will render your geometry in
        /// reduced detail, to make execution faster.
        /// Call EndExecution to restore high quality
        /// once you're done sending commands.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct BeginExecution {
            /// Should rendering occur, or not?
            /// If enabled, rendering will be low resolution until you call
            /// EndExecution.
            pub enable_render: bool,
        }

        /// Tell the engine you're finished execution,
        /// and it should resume rendering at high resolution.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder, Default)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct EndExecution {
        }

        /// Returns the closest edge to this point.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct ClosestEdge {
            /// The body whose edges are being queried.
            /// If not given, will search all bodies in the scene.
            #[serde(default)]
            pub object_id: Option<Uuid>,
            /// Find the edge closest to this point.
            /// Assumed to be in absolute coordinates, relative to global (scene) origin.
            pub closest_to: Point3d<f64>,
        }

        /// Gets debug information about a sketch
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SketchGetInfo {
            /// Which path to query
            pub path_id: ModelingCmdId,
        }

        /// Sets the KCL Version used by the engine.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct SetKclVersion {
            /// Which KCL version the following commands should be executed with.
            pub kcl_version: crate::KclVersion,
        }

        /// Create an anchor.
        /// Its ID is the ID of this command.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct AnchorCreate {
            /// How to create the anchor.
            pub params: AnchorCreateParams,
        }

        /// Solve an assembly definition from a stored starting pose.
        /// Store the resulting pose under the client-assigned ID and return the pose with the solve status.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct AssemblySolve {
            /// The assembly definition to solve.
            pub assembly_definition_id: Uuid,

            /// The starting pose in that definition.
            pub pose_id_initial: Uuid,

            /// The client-assigned ID for the resulting pose in that definition.
            pub pose_id_result: Uuid,
        }

        /// Define a part.
        /// Its ID is the ID of this command.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct PartDefinitionCreate {
            /// Geometric body that will be used for the part.
            /// Currently this removes the body from the 3D scene and moves it into the part definition.
            pub body_id: Uuid,
            // In the future, add options to
            // - copy (rather than move) the geometry into the part definition
            // - set material properties, BoM properties (like part/skew ID)
        }
        /// Create an assembly definition with its children, constraints, and starting poses.
        /// The definition's ID is the ID of this command.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, ModelingCmdVariant, Builder)]
        #[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
        #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
        #[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
        #[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
        pub struct AssemblyDefinitionCreate {
            /// Part instances to create as immediate children of the definition.
            pub part_instances: Vec<PartInstanceCreateParams>,

            /// ID of the part instance to hold fixed during solving.
            pub grounded_instance_id: Uuid,

            /// Anchors associated with part instances in this definition.
            pub anchors: Vec<MateTarget>,

            /// Constraints between pairs of anchors in this definition.
            pub mates: Vec<Mate>,

            /// Starting poses for this definition. At least one pose is required.
            pub poses: Vec<AssemblyPose>,
        }
    }
}

pub(crate) fn is_false(b: &bool) -> bool {
    !b
}

pub(crate) fn negative_one() -> i32 {
    -1
}

impl ModelingCmd {
    /// Is this command safe to run in an engine batch?
    pub fn is_safe_to_batch(&self) -> bool {
        use ModelingCmd::*;
        matches!(
            self,
            MovePathPen(_)
                | ExtendPath(_)
                | Extrude(_)
                | Revolve(_)
                | Solid3dFilletEdge(_)
                | ClosePath(_)
                | UpdateAnnotation(_)
                | ObjectVisible(_)
                | ObjectBringToFront(_)
                | Solid2dAddHole(_)
                | SendObject(_)
                | EntitySetOpacity(_)
                | PlaneSetColor(_)
                | SetTool(_)
        )
    }
}

/// File to import into the current scene.
#[derive(Clone, Serialize, Deserialize, JsonSchema, Eq, PartialEq, bon::Builder)]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "ts-rs", ts(export_to = "ModelingCmd.ts"))]
#[cfg_attr(not(feature = "unstable_exhaustive"), non_exhaustive)]
pub struct ImportFile {
    /// The file's full path, including file extension.
    pub path: String,
    /// The raw bytes of the file
    #[serde(
        serialize_with = "serde_bytes::serialize",
        deserialize_with = "serde_bytes::deserialize"
    )]
    pub data: Vec<u8>,
}

impl std::fmt::Debug for ImportFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImportFile")
            .field("path", &self.path)
            .field("data", &"<redacted>")
            .finish()
    }
}

impl ToggleGraphics {
    /// Enable graphics if true. Disable if false.
    pub fn enabled(graphics_enabled: bool) -> Self {
        Self::builder().graphics_enabled(graphics_enabled).build()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use crate::ModelingCmd;

    fn command() -> Value {
        json!({
            "type": "compute_orthographic_projection",
            "object_id": "00000000-0000-0000-0000-000000000001",
            "frame": {
                "origin": {"x": 25.4, "y": 0.0, "z": 0.0},
                "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                "y_axis": {"x": 0.0, "y": 1.0, "z": 0.0}
            }
        })
    }

    #[test]
    fn orthographic_projection_minimal_command_omits_overrides() {
        let wire = command();
        let parsed: ModelingCmd = serde_json::from_value(wire.clone()).unwrap();
        let ModelingCmd::ComputeOrthographicProjection(ref projection) = parsed else {
            panic!("wrong command variant");
        };
        assert!(projection.hidden_lines.is_none());
        assert!(projection.resolution.is_none());
        assert!(projection.tolerance.is_none());
        assert!(
            !parsed.is_safe_to_batch(),
            "a projection query must return its own result"
        );
        assert_eq!(serde_json::to_value(parsed).unwrap(), wire);
    }
}
