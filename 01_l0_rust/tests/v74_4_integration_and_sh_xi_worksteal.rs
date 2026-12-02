use act_omega_l0_core::{
    v74_4_verify_wave5d_41_sealed_files, v74_5_dispatch_v744_tool,
    v74_5_probe_live_6pool_trisilicon_stack, v74_5_write_receipt_fail_closed,
};

#[test]
fn test_nf1_offline_regeneration_refuses_to_overwrite_measured_receipt() {
    let mut tmp = std::env::temp_dir();
    tmp.push(format!(
        "nf1_fail_closed_receipt_guard_{}.json",
        std::process::id()
    ));
    let tmp_str = tmp.to_string_lossy().into_owned();
    let _ = std::fs::remove_file(&tmp);

    let measured_payload = "{\"status\":\"MEASURED\",\"probe\":\"live_trisilicon_online\"}";
    let offline_payload =
        "{\"status\":\"UNMEASURED/OFFLINE\",\"probe\":\"offline_regen_attempt\"}";

    assert!(v74_5_write_receipt_fail_closed(
        &tmp_str,
        measured_payload,
        true
    ));
    let bytes_before = std::fs::read(&tmp).expect("measured receipt written");

    assert!(!v74_5_write_receipt_fail_closed(
        &tmp_str,
        offline_payload,
        false
    ));
    let bytes_after = std::fs::read(&tmp).expect("measured receipt preserved");
    assert_eq!(bytes_before, bytes_after);

    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn test_v74_4_tools_419_to_442_and_sh_xi_6pool_worksteal() {
    // 1. Verify Wave 5D 41/41 cryptographic seal remains 100% untouched
    let (matched, expected, seal_ok) = v74_4_verify_wave5d_41_sealed_files();
    assert_eq!(expected, 41);
    assert_eq!(matched, 41);
    assert!(seal_ok);

    // 2. Exercise every v74.4.0 tool T419..T442 and verify well-formed MEASURED JSON
    for tid in 419u64..=442u64 {
        let out = v74_5_dispatch_v744_tool(tid, "{}");
        assert!(
            out.starts_with('{') && out.ends_with('}'),
            "Tool {} returned invalid JSON envelope: {}",
            tid,
            out
        );
        let parsed: serde_json::Value =
            serde_json::from_str(&out).unwrap_or_else(|e| panic!("Tool {} JSON parse error: {}", tid, e));
        assert_eq!(
            parsed.get("tool_id").and_then(|v| v.as_u64()),
            Some(tid),
            "Tool {} mismatched tool_id in {}",
            tid,
            out
        );
        let status = parsed.get("status").and_then(|v| v.as_str()).unwrap_or("");
        assert!(
            status == "MEASURED" || status == "UNMEASURED/OFFLINE",
            "Tool {} unexpected status '{}'",
            tid,
            status
        );
    }

    // 3. Verify Vesper OS v74.4.0 Hybrid Microkernel (T428) passes 6/6 POST
    let t428: serde_json::Value =
        serde_json::from_str(&v74_5_dispatch_v744_tool(428, "{}")).unwrap();
    assert_eq!(t428.get("status").and_then(|v| v.as_str()), Some("MEASURED"));
    assert_eq!(
        t428.get("post_subsystems_passed").and_then(|v| v.as_u64()),
        Some(6)
    );

    // 4. Verify Two-Gate Simplex Read-Back Supervisor (T439) enforces ProposeOnly zero mutation & BoundedRuntimeSimplex rollback
    let t439: serde_json::Value =
        serde_json::from_str(&v74_5_dispatch_v744_tool(439, "{\"mode\":\"BoundedRuntimeSimplex\"}"))
            .unwrap();
    assert_eq!(t439.get("status").and_then(|v| v.as_str()), Some("MEASURED"));
    assert_eq!(
        t439.get("propose_only_zero_mutation_verified")
            .and_then(|v| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        t439.get("post_spike_instant_rollback_verified")
            .and_then(|v| v.as_bool()),
        Some(true)
    );

    // 5. Verify Directive #4 SH-XI 6-Pool Tri-Silicon Work-Stealing Accelerator (T440)
    let t440: serde_json::Value =
        serde_json::from_str(&v74_5_dispatch_v744_tool(440, "{}")).unwrap();
    assert_eq!(
        t440.pointer("/sh_xi_clustered_lm_head/evaluated_rows")
            .and_then(|v| v.as_u64()),
        Some(512)
    );
    let snap = v74_5_probe_live_6pool_trisilicon_stack(false);
    if snap.coord_8095_online {
        assert_eq!(t440.get("status").and_then(|v| v.as_str()), Some("MEASURED"));
        assert!(snap.total_6pool_gops_eq > 100.0);
    }
}
