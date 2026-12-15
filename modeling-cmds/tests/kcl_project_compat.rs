//! Checks that moving KCL project types preserves consumers' existing import paths.

use kittycad_modeling_cmds::{kcl_project, shared};

#[test]
fn shared_project_types_and_builders_remain_compatible() {
    let file_builder: shared::KclFileBuilder = kcl_project::KclFile::builder();
    let file: shared::KclFile = file_builder
        .path("main.kcl".parse().unwrap())
        .contents(b"// KCL source".to_vec())
        .build();
    let file: kcl_project::KclFile = file;

    let project_builder: shared::KclProjectBuilder = kcl_project::KclProject::builder();
    let project: shared::KclProject = project_builder
        .files(vec![file])
        .entrypoint("main.kcl".parse().unwrap())
        .build();
    let project: kcl_project::KclProject = project;

    assert_eq!(project.entrypoint, project.files[0].path);
}

#[cfg(feature = "exec-kcl")]
#[test]
fn exec_kcl_project_types_and_builders_remain_compatible() {
    use kittycad_modeling_cmds::exec_kcl;

    let file_builder: exec_kcl::KclFileBuilder = kcl_project::KclFile::builder();
    let file: exec_kcl::KclFile = file_builder
        .path("main.kcl".parse().unwrap())
        .contents(b"// KCL source".to_vec())
        .build();
    let file: kcl_project::KclFile = file;

    let project_builder: exec_kcl::KclProjectBuilder = kcl_project::KclProject::builder();
    let project: exec_kcl::KclProject = project_builder
        .files(vec![file])
        .entrypoint("main.kcl".parse().unwrap())
        .build();
    let project: kcl_project::KclProject = project;

    assert_eq!(project.entrypoint, project.files[0].path);
}

#[cfg(all(feature = "exec-kcl", feature = "websocket"))]
#[test]
fn one_shot_kcl_request_retains_its_wire_format() {
    use kittycad_modeling_cmds::{exec_kcl::ExecKclParams, websocket::WebSocketRequest};
    use serde_json::json;

    let request_id = uuid::Uuid::new_v4();
    let legacy = json!({
        "type": "exec_kcl_project",
        "request_id": request_id,
        "project": { "files": [], "entrypoint": "main.kcl" }
    });
    let request: WebSocketRequest = serde_json::from_value(legacy.clone()).unwrap();
    let WebSocketRequest::ExecKclProject { project, params, .. } = &request else {
        panic!("expected a KCL project request");
    };
    assert!(!params.retain_sketch_state);
    assert_eq!(serde_json::to_value(&request).unwrap(), legacy);

    let retained = WebSocketRequest::exec_kcl_project(
        request_id,
        project.clone(),
        ExecKclParams::builder().retain_sketch_state(true).build(),
    );
    assert_eq!(
        serde_json::to_value(retained).unwrap()["params"],
        json!({ "retain_sketch_state": true })
    );
}

#[cfg(all(feature = "exec-kcl", feature = "websocket"))]
#[test]
fn retained_expression_request_round_trips_with_its_revision() {
    use kittycad_modeling_cmds::websocket::WebSocketRequest;
    use serde_json::json;

    let request_id = uuid::Uuid::new_v4();
    let base_request_id = uuid::Uuid::new_v4();
    let wire = json!({
        "type": "exec_kcl_expression",
        "request_id": request_id,
        "base_request_id": base_request_id,
        "source": "result = width / 2",
    });
    let request: WebSocketRequest = serde_json::from_value(wire.clone()).unwrap();
    assert!(
        matches!(&request, WebSocketRequest::ExecKclExpression { base_request_id: id, .. } if *id == base_request_id)
    );
    assert_eq!(serde_json::to_value(request).unwrap(), wire);
}
