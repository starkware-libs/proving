use air_infra::casm_state::CasmAddress;
use air_infra::core::air_fn::AirBuilder;
use air_infra::core::expressions::bool_expr::BoolExpr;
use air_infra::core::expressions::felt_expr::FeltExpr;
use air_infra::core::variables::ExtTable;
use air_infra::{const_bool_expr, const_expr};
use stwo_cairo_common::preprocessed_columns::preprocessed_trace::PreProcessedColumn;

#[cfg(test)]
use super::sha256::consts::SHA256_K;
#[cfg(test)]
use super::sha256::rounds::K_ROUNDS;

#[derive(Debug, Default, Clone)]
pub struct BlakeGateEnabler {}
impl ExtTable for BlakeGateEnabler {
    type T = FeltExpr;

    fn column_ids() -> Vec<String> {
        vec!["compress_enabler".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct Message0Addr {}
impl ExtTable for Message0Addr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["message0_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct Message1Addr {}
impl ExtTable for Message1Addr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["message1_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct Message2Addr {}
impl ExtTable for Message2Addr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["message2_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct Message3Addr {}
impl ExtTable for Message3Addr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["message3_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct StateBeforeAddr {}
impl ExtTable for StateBeforeAddr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["state_before_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct StateAfterAddr {}
impl ExtTable for StateAfterAddr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["state_after_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct FinalStateAddr {}
impl ExtTable for FinalStateAddr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["final_state_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeOutput0Multiplicity {}
impl ExtTable for BlakeOutput0Multiplicity {
    type T = FeltExpr;

    fn column_ids() -> Vec<String> {
        vec!["blake_output0_mults".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeOutput0Addr {}
impl ExtTable for BlakeOutput0Addr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_output0_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeOutput1Multiplicity {}
impl ExtTable for BlakeOutput1Multiplicity {
    type T = FeltExpr;

    fn column_ids() -> Vec<String> {
        vec!["blake_output1_mults".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeOutput1Addr {}
impl ExtTable for BlakeOutput1Addr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_output1_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct QM31OpsMultiplicity {}
impl ExtTable for QM31OpsMultiplicity {
    type T = FeltExpr;

    fn column_ids() -> Vec<String> {
        vec!["qm_31_ops_mults".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct Op0Addr {}
impl ExtTable for Op0Addr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["qm_31_ops_in_0_address".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct Op1Addr {}
impl ExtTable for Op1Addr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["qm_31_ops_in_1_address".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct DstAddr {}
impl ExtTable for DstAddr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["qm_31_ops_out_address".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeT {}
impl ExtTable for BlakeT {
    type T = [FeltExpr; 2];

    fn column_ids() -> Vec<String> {
        vec!["t0".to_string(), "t1".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }

    fn call_impl(&self, _air_builder: &mut AirBuilder) -> Self::T {
        [const_expr!(64), const_expr!(0)]
    }
}

#[derive(Debug, Default, Clone)]
pub struct FinalizeFlag {}
impl ExtTable for FinalizeFlag {
    type T = BoolExpr;

    fn column_ids() -> Vec<String> {
        vec!["finalize_flag".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }

    fn call_impl(&self, _air_builder: &mut AirBuilder) -> Self::T {
        const_bool_expr!(false)
    }
}

#[derive(Debug, Default, Clone)]
pub struct AddFlag {}
impl ExtTable for AddFlag {
    type T = BoolExpr;

    fn column_ids() -> Vec<String> {
        vec!["qm_31_ops_add_flag".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }

    fn call_impl(&self, _air_builder: &mut AirBuilder) -> Self::T {
        const_bool_expr!(false)
    }
}

#[derive(Debug, Default, Clone)]
pub struct SubFlag {}
impl ExtTable for SubFlag {
    type T = BoolExpr;

    fn column_ids() -> Vec<String> {
        vec!["qm_31_ops_sub_flag".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }

    fn call_impl(&self, _air_builder: &mut AirBuilder) -> Self::T {
        const_bool_expr!(false)
    }
}

#[derive(Debug, Default, Clone)]
pub struct MulFlag {}
impl ExtTable for MulFlag {
    type T = BoolExpr;

    fn column_ids() -> Vec<String> {
        vec!["qm_31_ops_mul_flag".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }

    fn call_impl(&self, _air_builder: &mut AirBuilder) -> Self::T {
        const_bool_expr!(true)
    }
}

#[derive(Debug, Default, Clone)]
pub struct PointwiseMulFlag {}
impl ExtTable for PointwiseMulFlag {
    type T = BoolExpr;

    fn column_ids() -> Vec<String> {
        vec!["qm_31_ops_pointwise_mul_flag".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }

    fn call_impl(&self, _air_builder: &mut AirBuilder) -> Self::T {
        const_bool_expr!(false)
    }
}

#[derive(Debug, Default, Clone)]
pub struct TripleXorInputAddr0 {}
impl ExtTable for TripleXorInputAddr0 {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["triple_xor_input_addr_0".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct TripleXorInputAddr1 {}
impl ExtTable for TripleXorInputAddr1 {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["triple_xor_input_addr_1".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct TripleXorInputAddr2 {}
impl ExtTable for TripleXorInputAddr2 {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["triple_xor_input_addr_2".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct TripleXorOutputAddr {}
impl ExtTable for TripleXorOutputAddr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["triple_xor_output_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct TripleXorMultiplicity {}
impl ExtTable for TripleXorMultiplicity {
    type T = FeltExpr;

    fn column_ids() -> Vec<String> {
        vec!["triple_xor_multiplicity".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateMultiplicity {}
impl ExtTable for BlakeGGateMultiplicity {
    type T = FeltExpr;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_multiplicity".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateInputAddrA {}
impl ExtTable for BlakeGGateInputAddrA {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_input_addr_a".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateInputAddrB {}
impl ExtTable for BlakeGGateInputAddrB {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_input_addr_b".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateInputAddrC {}
impl ExtTable for BlakeGGateInputAddrC {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_input_addr_c".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateInputAddrD {}
impl ExtTable for BlakeGGateInputAddrD {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_input_addr_d".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateInputAddrF0 {}
impl ExtTable for BlakeGGateInputAddrF0 {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_input_addr_f0".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateInputAddrF1 {}
impl ExtTable for BlakeGGateInputAddrF1 {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_input_addr_f1".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateOutputAddrA {}
impl ExtTable for BlakeGGateOutputAddrA {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_output_addr_a".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateOutputAddrB {}
impl ExtTable for BlakeGGateOutputAddrB {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_output_addr_b".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateOutputAddrC {}
impl ExtTable for BlakeGGateOutputAddrC {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_output_addr_c".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct BlakeGGateOutputAddrD {}
impl ExtTable for BlakeGGateOutputAddrD {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["blake_g_gate_output_addr_d".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct M31ToU32InputAddr {}
impl ExtTable for M31ToU32InputAddr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["m31_to_u32_input_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct M31ToU32OutputAddr {}
impl ExtTable for M31ToU32OutputAddr {
    type T = CasmAddress;

    fn column_ids() -> Vec<String> {
        vec!["m31_to_u32_output_addr".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

#[derive(Debug, Default, Clone)]
pub struct M31ToU32Multiplicity {}
impl ExtTable for M31ToU32Multiplicity {
    type T = FeltExpr;

    fn column_ids() -> Vec<String> {
        vec!["m31_to_u32_multiplicity".to_string()]
    }

    fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
        vec![]
    }
}

/// Declares external columns of a gate component: for each `Name: T = "column_id"`, a unit struct
/// `Name` whose [`ExtTable`] reads the single column `column_id` as a `T`. A trailing
/// `=> f(args)` makes `call_impl` return `f::<Name>(air_builder, args)` instead.
macro_rules! ext_columns {
    ($($name:ident: $t:ty = $id:literal $(=> $f:ident($($arg:expr),*))?),+ $(,)?) => {$(
        #[derive(Debug, Default, Clone)]
        pub struct $name {}
        impl ExtTable for $name {
            type T = $t;

            fn column_ids() -> Vec<String> {
                vec![$id.to_string()]
            }

            $(
                fn call_impl(&self, air_builder: &mut AirBuilder) -> Self::T {
                    $f::<Self>(air_builder, $($arg),*)
                }
            )?

            fn preprocessed_columns() -> Vec<Box<dyn PreProcessedColumn>> {
                vec![]
            }
        }
    )+};
}

ext_columns! {
    U32AddIn0Addr: CasmAddress = "u32_add_in0_addr",
    U32AddIn1Addr: CasmAddress = "u32_add_in1_addr",
    U32AddOutAddr: CasmAddress = "u32_add_out_addr",
    U32AddMultiplicity: FeltExpr = "u32_add_multiplicity",
}

ext_columns! {
    Sha256ScheduleWindowAddr0: CasmAddress = "sha256_schedule_window_addr_0",
    Sha256ScheduleWindowAddr1: CasmAddress = "sha256_schedule_window_addr_1",
    Sha256ScheduleWindowAddr2: CasmAddress = "sha256_schedule_window_addr_2",
    Sha256ScheduleWindowAddr3: CasmAddress = "sha256_schedule_window_addr_3",
    Sha256ScheduleWindowAddr4: CasmAddress = "sha256_schedule_window_addr_4",
    Sha256ScheduleWindowAddr5: CasmAddress = "sha256_schedule_window_addr_5",
    Sha256ScheduleWindowAddr6: CasmAddress = "sha256_schedule_window_addr_6",
    Sha256ScheduleWindowAddr7: CasmAddress = "sha256_schedule_window_addr_7",
    Sha256ScheduleWindowAddr8: CasmAddress = "sha256_schedule_window_addr_8",
    Sha256ScheduleWindowAddr9: CasmAddress = "sha256_schedule_window_addr_9",
    Sha256ScheduleWindowAddr10: CasmAddress = "sha256_schedule_window_addr_10",
    Sha256ScheduleWindowAddr11: CasmAddress = "sha256_schedule_window_addr_11",
    Sha256ScheduleWindowAddr12: CasmAddress = "sha256_schedule_window_addr_12",
    Sha256ScheduleWindowAddr13: CasmAddress = "sha256_schedule_window_addr_13",
    Sha256ScheduleWindowAddr14: CasmAddress = "sha256_schedule_window_addr_14",
    Sha256ScheduleWindowAddr15: CasmAddress = "sha256_schedule_window_addr_15",
    Sha256ScheduleOutAddr0: CasmAddress = "sha256_schedule_out_addr_0",
    Sha256ScheduleOutAddr1: CasmAddress = "sha256_schedule_out_addr_1",
    Sha256ScheduleOutAddr2: CasmAddress = "sha256_schedule_out_addr_2",
    Sha256ScheduleOutAddr3: CasmAddress = "sha256_schedule_out_addr_3",
    Sha256ScheduleOutAddr4: CasmAddress = "sha256_schedule_out_addr_4",
    Sha256ScheduleOutAddr5: CasmAddress = "sha256_schedule_out_addr_5",
    Sha256ScheduleOutAddr6: CasmAddress = "sha256_schedule_out_addr_6",
    Sha256ScheduleOutAddr7: CasmAddress = "sha256_schedule_out_addr_7",
    Sha256ScheduleMultiplicity: FeltExpr = "sha256_schedule_multiplicity",
}

ext_columns! {
    Sha256RoundsStateInAddr0: CasmAddress = "sha256_rounds_state_in_addr_0",
    Sha256RoundsStateInAddr1: CasmAddress = "sha256_rounds_state_in_addr_1",
    Sha256RoundsStateInAddr2: CasmAddress = "sha256_rounds_state_in_addr_2",
    Sha256RoundsStateInAddr3: CasmAddress = "sha256_rounds_state_in_addr_3",
    Sha256RoundsStateInAddr4: CasmAddress = "sha256_rounds_state_in_addr_4",
    Sha256RoundsStateInAddr5: CasmAddress = "sha256_rounds_state_in_addr_5",
    Sha256RoundsStateInAddr6: CasmAddress = "sha256_rounds_state_in_addr_6",
    Sha256RoundsStateInAddr7: CasmAddress = "sha256_rounds_state_in_addr_7",
    Sha256RoundsWAddr0: CasmAddress = "sha256_rounds_w_addr_0",
    Sha256RoundsWAddr1: CasmAddress = "sha256_rounds_w_addr_1",
    Sha256RoundsWAddr2: CasmAddress = "sha256_rounds_w_addr_2",
    Sha256RoundsWAddr3: CasmAddress = "sha256_rounds_w_addr_3",
    Sha256RoundsStateOutAddr0: CasmAddress = "sha256_rounds_state_out_addr_0",
    Sha256RoundsStateOutAddr1: CasmAddress = "sha256_rounds_state_out_addr_1",
    Sha256RoundsStateOutAddr2: CasmAddress = "sha256_rounds_state_out_addr_2",
    Sha256RoundsStateOutAddr3: CasmAddress = "sha256_rounds_state_out_addr_3",
    Sha256RoundsStateOutAddr4: CasmAddress = "sha256_rounds_state_out_addr_4",
    Sha256RoundsStateOutAddr5: CasmAddress = "sha256_rounds_state_out_addr_5",
    Sha256RoundsStateOutAddr6: CasmAddress = "sha256_rounds_state_out_addr_6",
    Sha256RoundsStateOutAddr7: CasmAddress = "sha256_rounds_state_out_addr_7",
    Sha256RoundsMultiplicity: FeltExpr = "sha256_rounds_multiplicity",
}

/// Reads the round-constant limb column `E` (`sha256_rounds_k_{lo,hi}_{round}`): an ordinary
/// preprocessed column, filled from the gate's `group` by `circuit_common`. In `run_air` tests, its
/// value is the low (`high = false`) or high 16-bit limb of `SHA256_K[K_ROUNDS·group + round]`,
/// where the test passes the gate's `group` as the row number.
fn sha256_rounds_k_limb<E: ExtTable<T = FeltExpr>>(
    _air_builder: &AirBuilder,
    _round: usize,
    _high: bool,
) -> FeltExpr {
    #[cfg(test)]
    if _air_builder.is_run_mode() {
        let group = _air_builder.row_number().expect("Row number not set");
        let k = SHA256_K[K_ROUNDS * group + _round];
        return const_expr!(if _high { k >> 16 } else { k & 0xffff });
    }
    E::new()
}

ext_columns! {
    Sha256RoundsKLo0: FeltExpr = "sha256_rounds_k_lo_0" => sha256_rounds_k_limb(0, false),
    Sha256RoundsKLo1: FeltExpr = "sha256_rounds_k_lo_1" => sha256_rounds_k_limb(1, false),
    Sha256RoundsKLo2: FeltExpr = "sha256_rounds_k_lo_2" => sha256_rounds_k_limb(2, false),
    Sha256RoundsKLo3: FeltExpr = "sha256_rounds_k_lo_3" => sha256_rounds_k_limb(3, false),
    Sha256RoundsKHi0: FeltExpr = "sha256_rounds_k_hi_0" => sha256_rounds_k_limb(0, true),
    Sha256RoundsKHi1: FeltExpr = "sha256_rounds_k_hi_1" => sha256_rounds_k_limb(1, true),
    Sha256RoundsKHi2: FeltExpr = "sha256_rounds_k_hi_2" => sha256_rounds_k_limb(2, true),
    Sha256RoundsKHi3: FeltExpr = "sha256_rounds_k_hi_3" => sha256_rounds_k_limb(3, true),
}
