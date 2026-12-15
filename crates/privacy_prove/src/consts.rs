use cairo_vm::cairo_run::Cairo0RunConfig;
use cairo_vm::types::layout_name::LayoutName;
use cairo_vm::vm::vm_core::DEFAULT_MAX_TRACEBACK_ENTRIES;
use privacy_common::consts::CAIRO_PCS_CONFIG;
use stwo_cairo_common::preprocessed_columns::preprocessed_trace::PreProcessedTraceVariant;
use stwo_cairo_prover::prover::{ChannelHash, LiftingSizePolicy, ProverParameters};

pub const CAIRO_RUN_CONFIG: Cairo0RunConfig<'_> = Cairo0RunConfig {
    trace_enabled: true,
    relocate_trace: false,
    layout: LayoutName::stwo_no_ecop,
    fill_holes: true,
    proof_mode: true,
    disable_trace_padding: true,
    entrypoint: "main",
    relocate_mem: false,
    dynamic_layout_params: None,
    secure_run: Some(false),
    allow_missing_builtins: Some(true),
    max_traceback_entries: DEFAULT_MAX_TRACEBACK_ENTRIES,
};

pub const CAIRO_PROVER_PARAMS: ProverParameters = ProverParameters {
    channel_hash: ChannelHash::Blake2s,
    fri_params: CAIRO_PCS_CONFIG.fri_params,
    preprocessed_trace: PreProcessedTraceVariant::CanonicalSmall,
    channel_salt: 0,
    store_polynomials_coefficients: true,
    include_all_preprocessed_columns: true,
    opt_n_id_to_big_components: Some(1),
    lifting_size_policy: LiftingSizePolicy::Fixed(CAIRO_PCS_CONFIG.trace_lifting_log_size),
};

pub const CIRCUIT_STORE_POLYNOMIALS_COEFFICIENTS: bool = true;
