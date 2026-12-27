//! Additional wire-protocol tests: version gating, resource/replica/key
//! validation boundaries, and serde round-trips of the request types.
use atto_control_protocol::{
    validate_api_version, validate_idempotency_key, validate_memory_limit,
    validate_process_generation, validate_replica_count, validate_resource_name, ActorLifecycle,
    ActorRef, ActorSnapshot, DeployRequest, GroupStateModel, MailboxStats, MemoryUsage,
    ProtocolError, ScaleGroupRequest, API_VERSION,
};
use uuid::Uuid;

#[test]
fn only_api_version_2_is_accepted() {
    assert_eq!(API_VERSION, 2);
    assert!(validate_api_version(2).is_ok());
    assert_eq!(
        validate_api_version(1),
        Err(ProtocolError::UnsupportedVersion(1))
    );
    assert_eq!(
        validate_api_version(3),
        Err(ProtocolError::UnsupportedVersion(3))
    );
}

#[test]
fn replica_and_memory_boundaries() {
    assert!(validate_replica_count(1).is_ok());
    assert!(validate_replica_count(100_000).is_ok());
    assert!(validate_replica_count(0).is_err());
    assert!(validate_replica_count(100_001).is_err());
    assert!(validate_memory_limit(None).is_ok());
    assert!(validate_memory_limit(Some(1)).is_ok());
    assert!(validate_memory_limit(Some(0)).is_err());
}

#[test]
fn nil_uuids_are_rejected_for_keys_and_generations() {
    assert!(validate_idempotency_key(Uuid::nil()).is_err());
    assert!(validate_idempotency_key(Uuid::new_v4()).is_ok());
    assert!(validate_process_generation(Uuid::nil()).is_err());
    assert!(validate_process_generation(Uuid::new_v4()).is_ok());
}

#[test]
fn resource_names_reject_traversal_and_unsafe_characters() {
    for bad in ["", ".", "..", "../x", "a/b", "a b", "a:b", &"x".repeat(129)] {
        assert!(validate_resource_name(bad).is_err(), "{bad:?}");
    }
    for good in ["workers", "group-1", "a.b_c", &"x".repeat(128)] {
        assert!(validate_resource_name(good).is_ok(), "{good:?}");
    }
}

#[test]
fn scale_and_deploy_requests_round_trip_through_json() {
    let scale = ScaleGroupRequest {
        api_version: API_VERSION,
        desired_replicas: 3,
        expected_generation: 42,
        expected_process_generation: Uuid::new_v4(),
        idempotency_key: Uuid::new_v4(),
    };
    let back: ScaleGroupRequest =
        serde_json::from_str(&serde_json::to_string(&scale).unwrap()).unwrap();
    assert_eq!(back, scale);

    let deploy = DeployRequest {
        api_version: API_VERSION,
        application: "demo".into(),
        version: "1.2.3".into(),
        actor_type: "Worker".into(),
        group: "workers".into(),
        replicas: 2,
        state_model: GroupStateModel::Stateless,
        memory_limit_bytes_per_actor: Some(1024),
        expected_process_generation: Uuid::new_v4(),
        idempotency_key: Uuid::new_v4(),
    };
    let back: DeployRequest =
        serde_json::from_str(&serde_json::to_string(&deploy).unwrap()).unwrap();
    assert_eq!(back, deploy);
}

#[test]
fn actor_snapshot_round_trip_preserves_lifecycle_and_mailbox() {
    let snapshot = ActorSnapshot {
        actor: ActorRef {
            id: Uuid::new_v4(),
            generation: 7,
        },
        group: "workers".into(),
        actor_type: "Worker".into(),
        lifecycle: ActorLifecycle::Running,
        memory: MemoryUsage {
            retained_bytes: 10,
            allocated_total_bytes: 20,
            freed_total_bytes: 10,
            mailbox_bytes: 1,
            stack_bytes: 2,
            native_bytes: 3,
            shared_retained_bytes: 4,
            unattributed_bytes: 5,
        },
        mailbox: MailboxStats {
            queued_messages: 1,
            queued_bytes: 8,
            messages_received_total: 9,
            messages_processed_total: 8,
            oldest_message_age_ms: Some(12),
        },
        cpu_time_ns: 100,
        last_state_change_unix_ms: 1_700_000_000_000,
    };
    let back: ActorSnapshot =
        serde_json::from_str(&serde_json::to_string(&snapshot).unwrap()).unwrap();
    assert_eq!(back, snapshot);
}
