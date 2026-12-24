// This file was created by the AIR team.

use crate::circuit_air::components::prelude::*;

pub const N_TRACE_COLUMNS: usize = 536;
pub const RELATION_USES_PER_ROW: [RelationUse; 2] = [
    RelationUse { relation_id: "Gate", uses: 12 },
    RelationUse { relation_id: "RangeCheck_16", uses: 12 },
];

pub struct Eval {
    pub claim: Claim,
    pub common_lookup_elements: relations::CommonLookupElements,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Claim {
    pub log_size: u32,
}
impl Claim {
    pub fn log_sizes(&self) -> TreeVec<Vec<u32>> {
        let trace_log_sizes = vec![self.log_size; N_TRACE_COLUMNS];
        let interaction_log_sizes = vec![self.log_size; SECURE_EXTENSION_DEGREE * 16];
        TreeVec::new(vec![trace_log_sizes, interaction_log_sizes])
    }
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct InteractionClaim {
    pub claimed_sum: SecureField,
}

pub type Component = FrameworkComponent<Eval>;

impl FrameworkEval for Eval {
    fn log_size(&self) -> u32 {
        self.claim.log_size
    }

    fn max_constraint_log_degree_bound(&self) -> u32 {
        self.log_size() + 1
    }

    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    fn evaluate<E: EvalAtRow>(&self, mut eval: E) -> E {
        let M31_1 = E::F::from(M31::from(1));
        let M31_1024 = E::F::from(M31::from(1024));
        let M31_128 = E::F::from(M31::from(128));
        let M31_16 = E::F::from(M31::from(16));
        let M31_16384 = E::F::from(M31::from(16384));
        let M31_2 = E::F::from(M31::from(2));
        let M31_2048 = E::F::from(M31::from(2048));
        let M31_256 = E::F::from(M31::from(256));
        let M31_32 = E::F::from(M31::from(32));
        let M31_32768 = E::F::from(M31::from(32768));
        let M31_4 = E::F::from(M31::from(4));
        let M31_4096 = E::F::from(M31::from(4096));
        let M31_512 = E::F::from(M31::from(512));
        let M31_64 = E::F::from(M31::from(64));
        let M31_65536 = E::F::from(M31::from(65536));
        let M31_8 = E::F::from(M31::from(8));
        let M31_8192 = E::F::from(M31::from(8192));
        let gate_relation_id = E::F::from(relations::GATE_RELATION_ID);
        let range_check_16_relation_id = E::F::from(relations::RANGE_CHECK_16_RELATION_ID);
        let sha256_rounds_k_lo_0 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_k_lo_0".to_owned(),
        });
        let sha256_rounds_k_hi_0 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_k_hi_0".to_owned(),
        });
        let sha256_rounds_k_lo_1 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_k_lo_1".to_owned(),
        });
        let sha256_rounds_k_hi_1 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_k_hi_1".to_owned(),
        });
        let sha256_rounds_k_lo_2 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_k_lo_2".to_owned(),
        });
        let sha256_rounds_k_hi_2 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_k_hi_2".to_owned(),
        });
        let sha256_rounds_k_lo_3 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_k_lo_3".to_owned(),
        });
        let sha256_rounds_k_hi_3 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_k_hi_3".to_owned(),
        });
        let sha256_rounds_state_in_addr_0 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_in_addr_0".to_owned(),
        });
        let sha256_rounds_state_in_addr_1 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_in_addr_1".to_owned(),
        });
        let sha256_rounds_state_in_addr_2 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_in_addr_2".to_owned(),
        });
        let sha256_rounds_state_in_addr_3 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_in_addr_3".to_owned(),
        });
        let sha256_rounds_state_in_addr_4 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_in_addr_4".to_owned(),
        });
        let sha256_rounds_state_in_addr_5 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_in_addr_5".to_owned(),
        });
        let sha256_rounds_state_in_addr_6 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_in_addr_6".to_owned(),
        });
        let sha256_rounds_state_in_addr_7 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_in_addr_7".to_owned(),
        });
        let sha256_rounds_w_addr_0 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_w_addr_0".to_owned(),
        });
        let sha256_rounds_w_addr_1 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_w_addr_1".to_owned(),
        });
        let sha256_rounds_w_addr_2 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_w_addr_2".to_owned(),
        });
        let sha256_rounds_w_addr_3 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_w_addr_3".to_owned(),
        });
        let sha256_rounds_state_out_addr_0 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_out_addr_0".to_owned(),
        });
        let sha256_rounds_multiplicity = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_multiplicity".to_owned(),
        });
        let sha256_rounds_state_out_addr_1 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_out_addr_1".to_owned(),
        });
        let sha256_rounds_state_out_addr_2 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_out_addr_2".to_owned(),
        });
        let sha256_rounds_state_out_addr_3 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_out_addr_3".to_owned(),
        });
        let sha256_rounds_state_out_addr_4 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_out_addr_4".to_owned(),
        });
        let sha256_rounds_state_out_addr_5 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_out_addr_5".to_owned(),
        });
        let sha256_rounds_state_out_addr_6 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_out_addr_6".to_owned(),
        });
        let sha256_rounds_state_out_addr_7 = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "sha256_rounds_state_out_addr_7".to_owned(),
        });
        let input_state_in_0_limb_0_col0 = eval.next_trace_mask();
        let input_state_in_0_limb_1_col1 = eval.next_trace_mask();
        let input_state_in_1_limb_0_col2 = eval.next_trace_mask();
        let input_state_in_1_limb_1_col3 = eval.next_trace_mask();
        let input_state_in_2_limb_0_col4 = eval.next_trace_mask();
        let input_state_in_2_limb_1_col5 = eval.next_trace_mask();
        let input_state_in_3_limb_0_col6 = eval.next_trace_mask();
        let input_state_in_3_limb_1_col7 = eval.next_trace_mask();
        let input_state_in_4_limb_0_col8 = eval.next_trace_mask();
        let input_state_in_4_limb_1_col9 = eval.next_trace_mask();
        let input_state_in_5_limb_0_col10 = eval.next_trace_mask();
        let input_state_in_5_limb_1_col11 = eval.next_trace_mask();
        let input_state_in_6_limb_0_col12 = eval.next_trace_mask();
        let input_state_in_6_limb_1_col13 = eval.next_trace_mask();
        let input_state_in_7_limb_0_col14 = eval.next_trace_mask();
        let input_state_in_7_limb_1_col15 = eval.next_trace_mask();
        let input_w_0_limb_0_col16 = eval.next_trace_mask();
        let input_w_0_limb_1_col17 = eval.next_trace_mask();
        let input_w_1_limb_0_col18 = eval.next_trace_mask();
        let input_w_1_limb_1_col19 = eval.next_trace_mask();
        let input_w_2_limb_0_col20 = eval.next_trace_mask();
        let input_w_2_limb_1_col21 = eval.next_trace_mask();
        let input_w_3_limb_0_col22 = eval.next_trace_mask();
        let input_w_3_limb_1_col23 = eval.next_trace_mask();
        let input_state_out_0_limb_0_col24 = eval.next_trace_mask();
        let input_state_out_0_limb_1_col25 = eval.next_trace_mask();
        let input_state_out_1_limb_0_col26 = eval.next_trace_mask();
        let input_state_out_1_limb_1_col27 = eval.next_trace_mask();
        let input_state_out_2_limb_0_col28 = eval.next_trace_mask();
        let input_state_out_2_limb_1_col29 = eval.next_trace_mask();
        let input_state_out_3_limb_0_col30 = eval.next_trace_mask();
        let input_state_out_3_limb_1_col31 = eval.next_trace_mask();
        let input_state_out_4_limb_0_col32 = eval.next_trace_mask();
        let input_state_out_4_limb_1_col33 = eval.next_trace_mask();
        let input_state_out_5_limb_0_col34 = eval.next_trace_mask();
        let input_state_out_5_limb_1_col35 = eval.next_trace_mask();
        let input_state_out_6_limb_0_col36 = eval.next_trace_mask();
        let input_state_out_6_limb_1_col37 = eval.next_trace_mask();
        let input_state_out_7_limb_0_col38 = eval.next_trace_mask();
        let input_state_out_7_limb_1_col39 = eval.next_trace_mask();
        let sha256_bit_col40 = eval.next_trace_mask();
        let sha256_bit_col41 = eval.next_trace_mask();
        let sha256_bit_col42 = eval.next_trace_mask();
        let sha256_bit_col43 = eval.next_trace_mask();
        let sha256_bit_col44 = eval.next_trace_mask();
        let sha256_bit_col45 = eval.next_trace_mask();
        let sha256_bit_col46 = eval.next_trace_mask();
        let sha256_bit_col47 = eval.next_trace_mask();
        let sha256_bit_col48 = eval.next_trace_mask();
        let sha256_bit_col49 = eval.next_trace_mask();
        let sha256_bit_col50 = eval.next_trace_mask();
        let sha256_bit_col51 = eval.next_trace_mask();
        let sha256_bit_col52 = eval.next_trace_mask();
        let sha256_bit_col53 = eval.next_trace_mask();
        let sha256_bit_col54 = eval.next_trace_mask();
        let sha256_bit_col55 = eval.next_trace_mask();
        let sha256_bit_col56 = eval.next_trace_mask();
        let sha256_bit_col57 = eval.next_trace_mask();
        let sha256_bit_col58 = eval.next_trace_mask();
        let sha256_bit_col59 = eval.next_trace_mask();
        let sha256_bit_col60 = eval.next_trace_mask();
        let sha256_bit_col61 = eval.next_trace_mask();
        let sha256_bit_col62 = eval.next_trace_mask();
        let sha256_bit_col63 = eval.next_trace_mask();
        let sha256_bit_col64 = eval.next_trace_mask();
        let sha256_bit_col65 = eval.next_trace_mask();
        let sha256_bit_col66 = eval.next_trace_mask();
        let sha256_bit_col67 = eval.next_trace_mask();
        let sha256_bit_col68 = eval.next_trace_mask();
        let sha256_bit_col69 = eval.next_trace_mask();
        let sha256_bit_col70 = eval.next_trace_mask();
        let sha256_bit_col71 = eval.next_trace_mask();
        let sha256_bit_col72 = eval.next_trace_mask();
        let sha256_bit_col73 = eval.next_trace_mask();
        let sha256_bit_col74 = eval.next_trace_mask();
        let sha256_bit_col75 = eval.next_trace_mask();
        let sha256_bit_col76 = eval.next_trace_mask();
        let sha256_bit_col77 = eval.next_trace_mask();
        let sha256_bit_col78 = eval.next_trace_mask();
        let sha256_bit_col79 = eval.next_trace_mask();
        let sha256_bit_col80 = eval.next_trace_mask();
        let sha256_bit_col81 = eval.next_trace_mask();
        let sha256_bit_col82 = eval.next_trace_mask();
        let sha256_bit_col83 = eval.next_trace_mask();
        let sha256_bit_col84 = eval.next_trace_mask();
        let sha256_bit_col85 = eval.next_trace_mask();
        let sha256_bit_col86 = eval.next_trace_mask();
        let sha256_bit_col87 = eval.next_trace_mask();
        let sha256_bit_col88 = eval.next_trace_mask();
        let sha256_bit_col89 = eval.next_trace_mask();
        let sha256_bit_col90 = eval.next_trace_mask();
        let sha256_bit_col91 = eval.next_trace_mask();
        let sha256_bit_col92 = eval.next_trace_mask();
        let sha256_bit_col93 = eval.next_trace_mask();
        let sha256_bit_col94 = eval.next_trace_mask();
        let sha256_bit_col95 = eval.next_trace_mask();
        let sha256_bit_col96 = eval.next_trace_mask();
        let sha256_bit_col97 = eval.next_trace_mask();
        let sha256_bit_col98 = eval.next_trace_mask();
        let sha256_bit_col99 = eval.next_trace_mask();
        let sha256_bit_col100 = eval.next_trace_mask();
        let sha256_bit_col101 = eval.next_trace_mask();
        let sha256_bit_col102 = eval.next_trace_mask();
        let sha256_bit_col103 = eval.next_trace_mask();
        let sha256_bit_col104 = eval.next_trace_mask();
        let sha256_bit_col105 = eval.next_trace_mask();
        let sha256_bit_col106 = eval.next_trace_mask();
        let sha256_bit_col107 = eval.next_trace_mask();
        let sha256_bit_col108 = eval.next_trace_mask();
        let sha256_bit_col109 = eval.next_trace_mask();
        let sha256_bit_col110 = eval.next_trace_mask();
        let sha256_bit_col111 = eval.next_trace_mask();
        let sha256_bit_col112 = eval.next_trace_mask();
        let sha256_bit_col113 = eval.next_trace_mask();
        let sha256_bit_col114 = eval.next_trace_mask();
        let sha256_bit_col115 = eval.next_trace_mask();
        let sha256_bit_col116 = eval.next_trace_mask();
        let sha256_bit_col117 = eval.next_trace_mask();
        let sha256_bit_col118 = eval.next_trace_mask();
        let sha256_bit_col119 = eval.next_trace_mask();
        let sha256_bit_col120 = eval.next_trace_mask();
        let sha256_bit_col121 = eval.next_trace_mask();
        let sha256_bit_col122 = eval.next_trace_mask();
        let sha256_bit_col123 = eval.next_trace_mask();
        let sha256_bit_col124 = eval.next_trace_mask();
        let sha256_bit_col125 = eval.next_trace_mask();
        let sha256_bit_col126 = eval.next_trace_mask();
        let sha256_bit_col127 = eval.next_trace_mask();
        let sha256_bit_col128 = eval.next_trace_mask();
        let sha256_bit_col129 = eval.next_trace_mask();
        let sha256_bit_col130 = eval.next_trace_mask();
        let sha256_bit_col131 = eval.next_trace_mask();
        let sha256_bit_col132 = eval.next_trace_mask();
        let sha256_bit_col133 = eval.next_trace_mask();
        let sha256_bit_col134 = eval.next_trace_mask();
        let sha256_bit_col135 = eval.next_trace_mask();
        let sha256_bit_col136 = eval.next_trace_mask();
        let sha256_bit_col137 = eval.next_trace_mask();
        let sha256_bit_col138 = eval.next_trace_mask();
        let sha256_bit_col139 = eval.next_trace_mask();
        let sha256_bit_col140 = eval.next_trace_mask();
        let sha256_bit_col141 = eval.next_trace_mask();
        let sha256_bit_col142 = eval.next_trace_mask();
        let sha256_bit_col143 = eval.next_trace_mask();
        let sha256_bit_col144 = eval.next_trace_mask();
        let sha256_bit_col145 = eval.next_trace_mask();
        let sha256_bit_col146 = eval.next_trace_mask();
        let sha256_bit_col147 = eval.next_trace_mask();
        let sha256_bit_col148 = eval.next_trace_mask();
        let sha256_bit_col149 = eval.next_trace_mask();
        let sha256_bit_col150 = eval.next_trace_mask();
        let sha256_bit_col151 = eval.next_trace_mask();
        let sha256_bit_col152 = eval.next_trace_mask();
        let sha256_bit_col153 = eval.next_trace_mask();
        let sha256_bit_col154 = eval.next_trace_mask();
        let sha256_bit_col155 = eval.next_trace_mask();
        let sha256_bit_col156 = eval.next_trace_mask();
        let sha256_bit_col157 = eval.next_trace_mask();
        let sha256_bit_col158 = eval.next_trace_mask();
        let sha256_bit_col159 = eval.next_trace_mask();
        let sha256_bit_col160 = eval.next_trace_mask();
        let sha256_bit_col161 = eval.next_trace_mask();
        let sha256_bit_col162 = eval.next_trace_mask();
        let sha256_bit_col163 = eval.next_trace_mask();
        let sha256_bit_col164 = eval.next_trace_mask();
        let sha256_bit_col165 = eval.next_trace_mask();
        let sha256_bit_col166 = eval.next_trace_mask();
        let sha256_bit_col167 = eval.next_trace_mask();
        let sha256_bit_col168 = eval.next_trace_mask();
        let sha256_bit_col169 = eval.next_trace_mask();
        let sha256_bit_col170 = eval.next_trace_mask();
        let sha256_bit_col171 = eval.next_trace_mask();
        let sha256_bit_col172 = eval.next_trace_mask();
        let sha256_bit_col173 = eval.next_trace_mask();
        let sha256_bit_col174 = eval.next_trace_mask();
        let sha256_bit_col175 = eval.next_trace_mask();
        let sha256_bit_col176 = eval.next_trace_mask();
        let sha256_bit_col177 = eval.next_trace_mask();
        let sha256_bit_col178 = eval.next_trace_mask();
        let sha256_bit_col179 = eval.next_trace_mask();
        let sha256_bit_col180 = eval.next_trace_mask();
        let sha256_bit_col181 = eval.next_trace_mask();
        let sha256_bit_col182 = eval.next_trace_mask();
        let sha256_bit_col183 = eval.next_trace_mask();
        let sha256_bit_col184 = eval.next_trace_mask();
        let sha256_bit_col185 = eval.next_trace_mask();
        let sha256_bit_col186 = eval.next_trace_mask();
        let sha256_bit_col187 = eval.next_trace_mask();
        let sha256_bit_col188 = eval.next_trace_mask();
        let sha256_bit_col189 = eval.next_trace_mask();
        let sha256_bit_col190 = eval.next_trace_mask();
        let sha256_bit_col191 = eval.next_trace_mask();
        let sha256_bit_col192 = eval.next_trace_mask();
        let sha256_bit_col193 = eval.next_trace_mask();
        let sha256_bit_col194 = eval.next_trace_mask();
        let sha256_bit_col195 = eval.next_trace_mask();
        let sha256_bit_col196 = eval.next_trace_mask();
        let sha256_bit_col197 = eval.next_trace_mask();
        let sha256_bit_col198 = eval.next_trace_mask();
        let sha256_bit_col199 = eval.next_trace_mask();
        let sha256_bit_col200 = eval.next_trace_mask();
        let sha256_bit_col201 = eval.next_trace_mask();
        let sha256_bit_col202 = eval.next_trace_mask();
        let sha256_bit_col203 = eval.next_trace_mask();
        let sha256_bit_col204 = eval.next_trace_mask();
        let sha256_bit_col205 = eval.next_trace_mask();
        let sha256_bit_col206 = eval.next_trace_mask();
        let sha256_bit_col207 = eval.next_trace_mask();
        let sha256_bit_col208 = eval.next_trace_mask();
        let sha256_bit_col209 = eval.next_trace_mask();
        let sha256_bit_col210 = eval.next_trace_mask();
        let sha256_bit_col211 = eval.next_trace_mask();
        let sha256_bit_col212 = eval.next_trace_mask();
        let sha256_bit_col213 = eval.next_trace_mask();
        let sha256_bit_col214 = eval.next_trace_mask();
        let sha256_bit_col215 = eval.next_trace_mask();
        let sha256_bit_col216 = eval.next_trace_mask();
        let sha256_bit_col217 = eval.next_trace_mask();
        let sha256_bit_col218 = eval.next_trace_mask();
        let sha256_bit_col219 = eval.next_trace_mask();
        let sha256_bit_col220 = eval.next_trace_mask();
        let sha256_bit_col221 = eval.next_trace_mask();
        let sha256_bit_col222 = eval.next_trace_mask();
        let sha256_bit_col223 = eval.next_trace_mask();
        let sha256_bit_col224 = eval.next_trace_mask();
        let sha256_bit_col225 = eval.next_trace_mask();
        let sha256_bit_col226 = eval.next_trace_mask();
        let sha256_bit_col227 = eval.next_trace_mask();
        let sha256_bit_col228 = eval.next_trace_mask();
        let sha256_bit_col229 = eval.next_trace_mask();
        let sha256_bit_col230 = eval.next_trace_mask();
        let sha256_bit_col231 = eval.next_trace_mask();
        let sum_bit_col232 = eval.next_trace_mask();
        let sum_bit_col233 = eval.next_trace_mask();
        let sum_bit_col234 = eval.next_trace_mask();
        let sum_bit_col235 = eval.next_trace_mask();
        let sum_bit_col236 = eval.next_trace_mask();
        let sum_bit_col237 = eval.next_trace_mask();
        let sum_bit_col238 = eval.next_trace_mask();
        let sum_bit_col239 = eval.next_trace_mask();
        let sum_bit_col240 = eval.next_trace_mask();
        let sum_bit_col241 = eval.next_trace_mask();
        let sum_bit_col242 = eval.next_trace_mask();
        let sum_bit_col243 = eval.next_trace_mask();
        let sum_bit_col244 = eval.next_trace_mask();
        let sum_bit_col245 = eval.next_trace_mask();
        let sum_bit_col246 = eval.next_trace_mask();
        let sum_bit_col247 = eval.next_trace_mask();
        let carry_lo_bit_col248 = eval.next_trace_mask();
        let carry_lo_bit_col249 = eval.next_trace_mask();
        let carry_lo_bit_col250 = eval.next_trace_mask();
        let sum_bit_col251 = eval.next_trace_mask();
        let sum_bit_col252 = eval.next_trace_mask();
        let sum_bit_col253 = eval.next_trace_mask();
        let sum_bit_col254 = eval.next_trace_mask();
        let sum_bit_col255 = eval.next_trace_mask();
        let sum_bit_col256 = eval.next_trace_mask();
        let sum_bit_col257 = eval.next_trace_mask();
        let sum_bit_col258 = eval.next_trace_mask();
        let sum_bit_col259 = eval.next_trace_mask();
        let sum_bit_col260 = eval.next_trace_mask();
        let sum_bit_col261 = eval.next_trace_mask();
        let sum_bit_col262 = eval.next_trace_mask();
        let sum_bit_col263 = eval.next_trace_mask();
        let sum_bit_col264 = eval.next_trace_mask();
        let sum_bit_col265 = eval.next_trace_mask();
        let sum_bit_col266 = eval.next_trace_mask();
        let carry_hi_bit_col267 = eval.next_trace_mask();
        let carry_hi_bit_col268 = eval.next_trace_mask();
        let carry_hi_bit_col269 = eval.next_trace_mask();
        let sum_bit_col270 = eval.next_trace_mask();
        let sum_bit_col271 = eval.next_trace_mask();
        let sum_bit_col272 = eval.next_trace_mask();
        let sum_bit_col273 = eval.next_trace_mask();
        let sum_bit_col274 = eval.next_trace_mask();
        let sum_bit_col275 = eval.next_trace_mask();
        let sum_bit_col276 = eval.next_trace_mask();
        let sum_bit_col277 = eval.next_trace_mask();
        let sum_bit_col278 = eval.next_trace_mask();
        let sum_bit_col279 = eval.next_trace_mask();
        let sum_bit_col280 = eval.next_trace_mask();
        let sum_bit_col281 = eval.next_trace_mask();
        let sum_bit_col282 = eval.next_trace_mask();
        let sum_bit_col283 = eval.next_trace_mask();
        let sum_bit_col284 = eval.next_trace_mask();
        let sum_bit_col285 = eval.next_trace_mask();
        let carry_lo_bit_col286 = eval.next_trace_mask();
        let carry_lo_bit_col287 = eval.next_trace_mask();
        let carry_lo_bit_col288 = eval.next_trace_mask();
        let sum_bit_col289 = eval.next_trace_mask();
        let sum_bit_col290 = eval.next_trace_mask();
        let sum_bit_col291 = eval.next_trace_mask();
        let sum_bit_col292 = eval.next_trace_mask();
        let sum_bit_col293 = eval.next_trace_mask();
        let sum_bit_col294 = eval.next_trace_mask();
        let sum_bit_col295 = eval.next_trace_mask();
        let sum_bit_col296 = eval.next_trace_mask();
        let sum_bit_col297 = eval.next_trace_mask();
        let sum_bit_col298 = eval.next_trace_mask();
        let sum_bit_col299 = eval.next_trace_mask();
        let sum_bit_col300 = eval.next_trace_mask();
        let sum_bit_col301 = eval.next_trace_mask();
        let sum_bit_col302 = eval.next_trace_mask();
        let sum_bit_col303 = eval.next_trace_mask();
        let sum_bit_col304 = eval.next_trace_mask();
        let carry_hi_bit_col305 = eval.next_trace_mask();
        let carry_hi_bit_col306 = eval.next_trace_mask();
        let carry_hi_bit_col307 = eval.next_trace_mask();
        let sum_bit_col308 = eval.next_trace_mask();
        let sum_bit_col309 = eval.next_trace_mask();
        let sum_bit_col310 = eval.next_trace_mask();
        let sum_bit_col311 = eval.next_trace_mask();
        let sum_bit_col312 = eval.next_trace_mask();
        let sum_bit_col313 = eval.next_trace_mask();
        let sum_bit_col314 = eval.next_trace_mask();
        let sum_bit_col315 = eval.next_trace_mask();
        let sum_bit_col316 = eval.next_trace_mask();
        let sum_bit_col317 = eval.next_trace_mask();
        let sum_bit_col318 = eval.next_trace_mask();
        let sum_bit_col319 = eval.next_trace_mask();
        let sum_bit_col320 = eval.next_trace_mask();
        let sum_bit_col321 = eval.next_trace_mask();
        let sum_bit_col322 = eval.next_trace_mask();
        let sum_bit_col323 = eval.next_trace_mask();
        let carry_lo_bit_col324 = eval.next_trace_mask();
        let carry_lo_bit_col325 = eval.next_trace_mask();
        let carry_lo_bit_col326 = eval.next_trace_mask();
        let sum_bit_col327 = eval.next_trace_mask();
        let sum_bit_col328 = eval.next_trace_mask();
        let sum_bit_col329 = eval.next_trace_mask();
        let sum_bit_col330 = eval.next_trace_mask();
        let sum_bit_col331 = eval.next_trace_mask();
        let sum_bit_col332 = eval.next_trace_mask();
        let sum_bit_col333 = eval.next_trace_mask();
        let sum_bit_col334 = eval.next_trace_mask();
        let sum_bit_col335 = eval.next_trace_mask();
        let sum_bit_col336 = eval.next_trace_mask();
        let sum_bit_col337 = eval.next_trace_mask();
        let sum_bit_col338 = eval.next_trace_mask();
        let sum_bit_col339 = eval.next_trace_mask();
        let sum_bit_col340 = eval.next_trace_mask();
        let sum_bit_col341 = eval.next_trace_mask();
        let sum_bit_col342 = eval.next_trace_mask();
        let carry_hi_bit_col343 = eval.next_trace_mask();
        let carry_hi_bit_col344 = eval.next_trace_mask();
        let carry_hi_bit_col345 = eval.next_trace_mask();
        let sum_bit_col346 = eval.next_trace_mask();
        let sum_bit_col347 = eval.next_trace_mask();
        let sum_bit_col348 = eval.next_trace_mask();
        let sum_bit_col349 = eval.next_trace_mask();
        let sum_bit_col350 = eval.next_trace_mask();
        let sum_bit_col351 = eval.next_trace_mask();
        let sum_bit_col352 = eval.next_trace_mask();
        let sum_bit_col353 = eval.next_trace_mask();
        let sum_bit_col354 = eval.next_trace_mask();
        let sum_bit_col355 = eval.next_trace_mask();
        let sum_bit_col356 = eval.next_trace_mask();
        let sum_bit_col357 = eval.next_trace_mask();
        let sum_bit_col358 = eval.next_trace_mask();
        let sum_bit_col359 = eval.next_trace_mask();
        let sum_bit_col360 = eval.next_trace_mask();
        let sum_bit_col361 = eval.next_trace_mask();
        let carry_lo_bit_col362 = eval.next_trace_mask();
        let carry_lo_bit_col363 = eval.next_trace_mask();
        let carry_lo_bit_col364 = eval.next_trace_mask();
        let sum_bit_col365 = eval.next_trace_mask();
        let sum_bit_col366 = eval.next_trace_mask();
        let sum_bit_col367 = eval.next_trace_mask();
        let sum_bit_col368 = eval.next_trace_mask();
        let sum_bit_col369 = eval.next_trace_mask();
        let sum_bit_col370 = eval.next_trace_mask();
        let sum_bit_col371 = eval.next_trace_mask();
        let sum_bit_col372 = eval.next_trace_mask();
        let sum_bit_col373 = eval.next_trace_mask();
        let sum_bit_col374 = eval.next_trace_mask();
        let sum_bit_col375 = eval.next_trace_mask();
        let sum_bit_col376 = eval.next_trace_mask();
        let sum_bit_col377 = eval.next_trace_mask();
        let sum_bit_col378 = eval.next_trace_mask();
        let sum_bit_col379 = eval.next_trace_mask();
        let sum_bit_col380 = eval.next_trace_mask();
        let carry_hi_bit_col381 = eval.next_trace_mask();
        let carry_hi_bit_col382 = eval.next_trace_mask();
        let carry_hi_bit_col383 = eval.next_trace_mask();
        let sum_bit_col384 = eval.next_trace_mask();
        let sum_bit_col385 = eval.next_trace_mask();
        let sum_bit_col386 = eval.next_trace_mask();
        let sum_bit_col387 = eval.next_trace_mask();
        let sum_bit_col388 = eval.next_trace_mask();
        let sum_bit_col389 = eval.next_trace_mask();
        let sum_bit_col390 = eval.next_trace_mask();
        let sum_bit_col391 = eval.next_trace_mask();
        let sum_bit_col392 = eval.next_trace_mask();
        let sum_bit_col393 = eval.next_trace_mask();
        let sum_bit_col394 = eval.next_trace_mask();
        let sum_bit_col395 = eval.next_trace_mask();
        let sum_bit_col396 = eval.next_trace_mask();
        let sum_bit_col397 = eval.next_trace_mask();
        let sum_bit_col398 = eval.next_trace_mask();
        let sum_bit_col399 = eval.next_trace_mask();
        let carry_lo_bit_col400 = eval.next_trace_mask();
        let carry_lo_bit_col401 = eval.next_trace_mask();
        let carry_lo_bit_col402 = eval.next_trace_mask();
        let sum_bit_col403 = eval.next_trace_mask();
        let sum_bit_col404 = eval.next_trace_mask();
        let sum_bit_col405 = eval.next_trace_mask();
        let sum_bit_col406 = eval.next_trace_mask();
        let sum_bit_col407 = eval.next_trace_mask();
        let sum_bit_col408 = eval.next_trace_mask();
        let sum_bit_col409 = eval.next_trace_mask();
        let sum_bit_col410 = eval.next_trace_mask();
        let sum_bit_col411 = eval.next_trace_mask();
        let sum_bit_col412 = eval.next_trace_mask();
        let sum_bit_col413 = eval.next_trace_mask();
        let sum_bit_col414 = eval.next_trace_mask();
        let sum_bit_col415 = eval.next_trace_mask();
        let sum_bit_col416 = eval.next_trace_mask();
        let sum_bit_col417 = eval.next_trace_mask();
        let sum_bit_col418 = eval.next_trace_mask();
        let carry_hi_bit_col419 = eval.next_trace_mask();
        let carry_hi_bit_col420 = eval.next_trace_mask();
        let carry_hi_bit_col421 = eval.next_trace_mask();
        let sum_bit_col422 = eval.next_trace_mask();
        let sum_bit_col423 = eval.next_trace_mask();
        let sum_bit_col424 = eval.next_trace_mask();
        let sum_bit_col425 = eval.next_trace_mask();
        let sum_bit_col426 = eval.next_trace_mask();
        let sum_bit_col427 = eval.next_trace_mask();
        let sum_bit_col428 = eval.next_trace_mask();
        let sum_bit_col429 = eval.next_trace_mask();
        let sum_bit_col430 = eval.next_trace_mask();
        let sum_bit_col431 = eval.next_trace_mask();
        let sum_bit_col432 = eval.next_trace_mask();
        let sum_bit_col433 = eval.next_trace_mask();
        let sum_bit_col434 = eval.next_trace_mask();
        let sum_bit_col435 = eval.next_trace_mask();
        let sum_bit_col436 = eval.next_trace_mask();
        let sum_bit_col437 = eval.next_trace_mask();
        let carry_lo_bit_col438 = eval.next_trace_mask();
        let carry_lo_bit_col439 = eval.next_trace_mask();
        let carry_lo_bit_col440 = eval.next_trace_mask();
        let sum_bit_col441 = eval.next_trace_mask();
        let sum_bit_col442 = eval.next_trace_mask();
        let sum_bit_col443 = eval.next_trace_mask();
        let sum_bit_col444 = eval.next_trace_mask();
        let sum_bit_col445 = eval.next_trace_mask();
        let sum_bit_col446 = eval.next_trace_mask();
        let sum_bit_col447 = eval.next_trace_mask();
        let sum_bit_col448 = eval.next_trace_mask();
        let sum_bit_col449 = eval.next_trace_mask();
        let sum_bit_col450 = eval.next_trace_mask();
        let sum_bit_col451 = eval.next_trace_mask();
        let sum_bit_col452 = eval.next_trace_mask();
        let sum_bit_col453 = eval.next_trace_mask();
        let sum_bit_col454 = eval.next_trace_mask();
        let sum_bit_col455 = eval.next_trace_mask();
        let sum_bit_col456 = eval.next_trace_mask();
        let carry_hi_bit_col457 = eval.next_trace_mask();
        let carry_hi_bit_col458 = eval.next_trace_mask();
        let carry_hi_bit_col459 = eval.next_trace_mask();
        let sum_bit_col460 = eval.next_trace_mask();
        let sum_bit_col461 = eval.next_trace_mask();
        let sum_bit_col462 = eval.next_trace_mask();
        let sum_bit_col463 = eval.next_trace_mask();
        let sum_bit_col464 = eval.next_trace_mask();
        let sum_bit_col465 = eval.next_trace_mask();
        let sum_bit_col466 = eval.next_trace_mask();
        let sum_bit_col467 = eval.next_trace_mask();
        let sum_bit_col468 = eval.next_trace_mask();
        let sum_bit_col469 = eval.next_trace_mask();
        let sum_bit_col470 = eval.next_trace_mask();
        let sum_bit_col471 = eval.next_trace_mask();
        let sum_bit_col472 = eval.next_trace_mask();
        let sum_bit_col473 = eval.next_trace_mask();
        let sum_bit_col474 = eval.next_trace_mask();
        let sum_bit_col475 = eval.next_trace_mask();
        let carry_lo_bit_col476 = eval.next_trace_mask();
        let carry_lo_bit_col477 = eval.next_trace_mask();
        let carry_lo_bit_col478 = eval.next_trace_mask();
        let sum_bit_col479 = eval.next_trace_mask();
        let sum_bit_col480 = eval.next_trace_mask();
        let sum_bit_col481 = eval.next_trace_mask();
        let sum_bit_col482 = eval.next_trace_mask();
        let sum_bit_col483 = eval.next_trace_mask();
        let sum_bit_col484 = eval.next_trace_mask();
        let sum_bit_col485 = eval.next_trace_mask();
        let sum_bit_col486 = eval.next_trace_mask();
        let sum_bit_col487 = eval.next_trace_mask();
        let sum_bit_col488 = eval.next_trace_mask();
        let sum_bit_col489 = eval.next_trace_mask();
        let sum_bit_col490 = eval.next_trace_mask();
        let sum_bit_col491 = eval.next_trace_mask();
        let sum_bit_col492 = eval.next_trace_mask();
        let sum_bit_col493 = eval.next_trace_mask();
        let sum_bit_col494 = eval.next_trace_mask();
        let carry_hi_bit_col495 = eval.next_trace_mask();
        let carry_hi_bit_col496 = eval.next_trace_mask();
        let carry_hi_bit_col497 = eval.next_trace_mask();
        let sum_bit_col498 = eval.next_trace_mask();
        let sum_bit_col499 = eval.next_trace_mask();
        let sum_bit_col500 = eval.next_trace_mask();
        let sum_bit_col501 = eval.next_trace_mask();
        let sum_bit_col502 = eval.next_trace_mask();
        let sum_bit_col503 = eval.next_trace_mask();
        let sum_bit_col504 = eval.next_trace_mask();
        let sum_bit_col505 = eval.next_trace_mask();
        let sum_bit_col506 = eval.next_trace_mask();
        let sum_bit_col507 = eval.next_trace_mask();
        let sum_bit_col508 = eval.next_trace_mask();
        let sum_bit_col509 = eval.next_trace_mask();
        let sum_bit_col510 = eval.next_trace_mask();
        let sum_bit_col511 = eval.next_trace_mask();
        let sum_bit_col512 = eval.next_trace_mask();
        let sum_bit_col513 = eval.next_trace_mask();
        let carry_lo_bit_col514 = eval.next_trace_mask();
        let carry_lo_bit_col515 = eval.next_trace_mask();
        let carry_lo_bit_col516 = eval.next_trace_mask();
        let sum_bit_col517 = eval.next_trace_mask();
        let sum_bit_col518 = eval.next_trace_mask();
        let sum_bit_col519 = eval.next_trace_mask();
        let sum_bit_col520 = eval.next_trace_mask();
        let sum_bit_col521 = eval.next_trace_mask();
        let sum_bit_col522 = eval.next_trace_mask();
        let sum_bit_col523 = eval.next_trace_mask();
        let sum_bit_col524 = eval.next_trace_mask();
        let sum_bit_col525 = eval.next_trace_mask();
        let sum_bit_col526 = eval.next_trace_mask();
        let sum_bit_col527 = eval.next_trace_mask();
        let sum_bit_col528 = eval.next_trace_mask();
        let sum_bit_col529 = eval.next_trace_mask();
        let sum_bit_col530 = eval.next_trace_mask();
        let sum_bit_col531 = eval.next_trace_mask();
        let sum_bit_col532 = eval.next_trace_mask();
        let carry_hi_bit_col533 = eval.next_trace_mask();
        let carry_hi_bit_col534 = eval.next_trace_mask();
        let carry_hi_bit_col535 = eval.next_trace_mask();

        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col40.clone() * (sha256_bit_col40.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col41.clone() * (sha256_bit_col41.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col42.clone() * (sha256_bit_col42.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col43.clone() * (sha256_bit_col43.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col44.clone() * (sha256_bit_col44.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col45.clone() * (sha256_bit_col45.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col46.clone() * (sha256_bit_col46.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col47.clone() * (sha256_bit_col47.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col48.clone() * (sha256_bit_col48.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col49.clone() * (sha256_bit_col49.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col50.clone() * (sha256_bit_col50.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col51.clone() * (sha256_bit_col51.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col52.clone() * (sha256_bit_col52.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col53.clone() * (sha256_bit_col53.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col54.clone() * (sha256_bit_col54.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col55.clone() * (sha256_bit_col55.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col56.clone() * (sha256_bit_col56.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col57.clone() * (sha256_bit_col57.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col58.clone() * (sha256_bit_col58.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col59.clone() * (sha256_bit_col59.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col60.clone() * (sha256_bit_col60.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col61.clone() * (sha256_bit_col61.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col62.clone() * (sha256_bit_col62.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col63.clone() * (sha256_bit_col63.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col64.clone() * (sha256_bit_col64.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col65.clone() * (sha256_bit_col65.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col66.clone() * (sha256_bit_col66.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col67.clone() * (sha256_bit_col67.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col68.clone() * (sha256_bit_col68.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col69.clone() * (sha256_bit_col69.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col70.clone() * (sha256_bit_col70.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col71.clone() * (sha256_bit_col71.clone() - M31_1.clone())),
        );
        // low limb recomposition.
        eval.add_constraint(
            (input_state_in_0_limb_0_col0.clone()
                - (((((((((((((((sha256_bit_col40.clone()
                    + (sha256_bit_col41.clone() * M31_2.clone()))
                    + (sha256_bit_col42.clone() * M31_4.clone()))
                    + (sha256_bit_col43.clone() * M31_8.clone()))
                    + (sha256_bit_col44.clone() * M31_16.clone()))
                    + (sha256_bit_col45.clone() * M31_32.clone()))
                    + (sha256_bit_col46.clone() * M31_64.clone()))
                    + (sha256_bit_col47.clone() * M31_128.clone()))
                    + (sha256_bit_col48.clone() * M31_256.clone()))
                    + (sha256_bit_col49.clone() * M31_512.clone()))
                    + (sha256_bit_col50.clone() * M31_1024.clone()))
                    + (sha256_bit_col51.clone() * M31_2048.clone()))
                    + (sha256_bit_col52.clone() * M31_4096.clone()))
                    + (sha256_bit_col53.clone() * M31_8192.clone()))
                    + (sha256_bit_col54.clone() * M31_16384.clone()))
                    + (sha256_bit_col55.clone() * M31_32768.clone()))),
        );
        // high limb recomposition.
        eval.add_constraint(
            (input_state_in_0_limb_1_col1.clone()
                - (((((((((((((((sha256_bit_col56.clone()
                    + (sha256_bit_col57.clone() * M31_2.clone()))
                    + (sha256_bit_col58.clone() * M31_4.clone()))
                    + (sha256_bit_col59.clone() * M31_8.clone()))
                    + (sha256_bit_col60.clone() * M31_16.clone()))
                    + (sha256_bit_col61.clone() * M31_32.clone()))
                    + (sha256_bit_col62.clone() * M31_64.clone()))
                    + (sha256_bit_col63.clone() * M31_128.clone()))
                    + (sha256_bit_col64.clone() * M31_256.clone()))
                    + (sha256_bit_col65.clone() * M31_512.clone()))
                    + (sha256_bit_col66.clone() * M31_1024.clone()))
                    + (sha256_bit_col67.clone() * M31_2048.clone()))
                    + (sha256_bit_col68.clone() * M31_4096.clone()))
                    + (sha256_bit_col69.clone() * M31_8192.clone()))
                    + (sha256_bit_col70.clone() * M31_16384.clone()))
                    + (sha256_bit_col71.clone() * M31_32768.clone()))),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col72.clone() * (sha256_bit_col72.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col73.clone() * (sha256_bit_col73.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col74.clone() * (sha256_bit_col74.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col75.clone() * (sha256_bit_col75.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col76.clone() * (sha256_bit_col76.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col77.clone() * (sha256_bit_col77.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col78.clone() * (sha256_bit_col78.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col79.clone() * (sha256_bit_col79.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col80.clone() * (sha256_bit_col80.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col81.clone() * (sha256_bit_col81.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col82.clone() * (sha256_bit_col82.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col83.clone() * (sha256_bit_col83.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col84.clone() * (sha256_bit_col84.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col85.clone() * (sha256_bit_col85.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col86.clone() * (sha256_bit_col86.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col87.clone() * (sha256_bit_col87.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col88.clone() * (sha256_bit_col88.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col89.clone() * (sha256_bit_col89.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col90.clone() * (sha256_bit_col90.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col91.clone() * (sha256_bit_col91.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col92.clone() * (sha256_bit_col92.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col93.clone() * (sha256_bit_col93.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col94.clone() * (sha256_bit_col94.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col95.clone() * (sha256_bit_col95.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col96.clone() * (sha256_bit_col96.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col97.clone() * (sha256_bit_col97.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col98.clone() * (sha256_bit_col98.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col99.clone() * (sha256_bit_col99.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col100.clone() * (sha256_bit_col100.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col101.clone() * (sha256_bit_col101.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col102.clone() * (sha256_bit_col102.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col103.clone() * (sha256_bit_col103.clone() - M31_1.clone())),
        );
        // low limb recomposition.
        eval.add_constraint(
            (input_state_in_1_limb_0_col2.clone()
                - (((((((((((((((sha256_bit_col72.clone()
                    + (sha256_bit_col73.clone() * M31_2.clone()))
                    + (sha256_bit_col74.clone() * M31_4.clone()))
                    + (sha256_bit_col75.clone() * M31_8.clone()))
                    + (sha256_bit_col76.clone() * M31_16.clone()))
                    + (sha256_bit_col77.clone() * M31_32.clone()))
                    + (sha256_bit_col78.clone() * M31_64.clone()))
                    + (sha256_bit_col79.clone() * M31_128.clone()))
                    + (sha256_bit_col80.clone() * M31_256.clone()))
                    + (sha256_bit_col81.clone() * M31_512.clone()))
                    + (sha256_bit_col82.clone() * M31_1024.clone()))
                    + (sha256_bit_col83.clone() * M31_2048.clone()))
                    + (sha256_bit_col84.clone() * M31_4096.clone()))
                    + (sha256_bit_col85.clone() * M31_8192.clone()))
                    + (sha256_bit_col86.clone() * M31_16384.clone()))
                    + (sha256_bit_col87.clone() * M31_32768.clone()))),
        );
        // high limb recomposition.
        eval.add_constraint(
            (input_state_in_1_limb_1_col3.clone()
                - (((((((((((((((sha256_bit_col88.clone()
                    + (sha256_bit_col89.clone() * M31_2.clone()))
                    + (sha256_bit_col90.clone() * M31_4.clone()))
                    + (sha256_bit_col91.clone() * M31_8.clone()))
                    + (sha256_bit_col92.clone() * M31_16.clone()))
                    + (sha256_bit_col93.clone() * M31_32.clone()))
                    + (sha256_bit_col94.clone() * M31_64.clone()))
                    + (sha256_bit_col95.clone() * M31_128.clone()))
                    + (sha256_bit_col96.clone() * M31_256.clone()))
                    + (sha256_bit_col97.clone() * M31_512.clone()))
                    + (sha256_bit_col98.clone() * M31_1024.clone()))
                    + (sha256_bit_col99.clone() * M31_2048.clone()))
                    + (sha256_bit_col100.clone() * M31_4096.clone()))
                    + (sha256_bit_col101.clone() * M31_8192.clone()))
                    + (sha256_bit_col102.clone() * M31_16384.clone()))
                    + (sha256_bit_col103.clone() * M31_32768.clone()))),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col104.clone() * (sha256_bit_col104.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col105.clone() * (sha256_bit_col105.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col106.clone() * (sha256_bit_col106.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col107.clone() * (sha256_bit_col107.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col108.clone() * (sha256_bit_col108.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col109.clone() * (sha256_bit_col109.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col110.clone() * (sha256_bit_col110.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col111.clone() * (sha256_bit_col111.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col112.clone() * (sha256_bit_col112.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col113.clone() * (sha256_bit_col113.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col114.clone() * (sha256_bit_col114.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col115.clone() * (sha256_bit_col115.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col116.clone() * (sha256_bit_col116.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col117.clone() * (sha256_bit_col117.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col118.clone() * (sha256_bit_col118.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col119.clone() * (sha256_bit_col119.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col120.clone() * (sha256_bit_col120.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col121.clone() * (sha256_bit_col121.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col122.clone() * (sha256_bit_col122.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col123.clone() * (sha256_bit_col123.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col124.clone() * (sha256_bit_col124.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col125.clone() * (sha256_bit_col125.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col126.clone() * (sha256_bit_col126.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col127.clone() * (sha256_bit_col127.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col128.clone() * (sha256_bit_col128.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col129.clone() * (sha256_bit_col129.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col130.clone() * (sha256_bit_col130.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col131.clone() * (sha256_bit_col131.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col132.clone() * (sha256_bit_col132.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col133.clone() * (sha256_bit_col133.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col134.clone() * (sha256_bit_col134.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col135.clone() * (sha256_bit_col135.clone() - M31_1.clone())),
        );
        // low limb recomposition.
        eval.add_constraint(
            (input_state_in_2_limb_0_col4.clone()
                - (((((((((((((((sha256_bit_col104.clone()
                    + (sha256_bit_col105.clone() * M31_2.clone()))
                    + (sha256_bit_col106.clone() * M31_4.clone()))
                    + (sha256_bit_col107.clone() * M31_8.clone()))
                    + (sha256_bit_col108.clone() * M31_16.clone()))
                    + (sha256_bit_col109.clone() * M31_32.clone()))
                    + (sha256_bit_col110.clone() * M31_64.clone()))
                    + (sha256_bit_col111.clone() * M31_128.clone()))
                    + (sha256_bit_col112.clone() * M31_256.clone()))
                    + (sha256_bit_col113.clone() * M31_512.clone()))
                    + (sha256_bit_col114.clone() * M31_1024.clone()))
                    + (sha256_bit_col115.clone() * M31_2048.clone()))
                    + (sha256_bit_col116.clone() * M31_4096.clone()))
                    + (sha256_bit_col117.clone() * M31_8192.clone()))
                    + (sha256_bit_col118.clone() * M31_16384.clone()))
                    + (sha256_bit_col119.clone() * M31_32768.clone()))),
        );
        // high limb recomposition.
        eval.add_constraint(
            (input_state_in_2_limb_1_col5.clone()
                - (((((((((((((((sha256_bit_col120.clone()
                    + (sha256_bit_col121.clone() * M31_2.clone()))
                    + (sha256_bit_col122.clone() * M31_4.clone()))
                    + (sha256_bit_col123.clone() * M31_8.clone()))
                    + (sha256_bit_col124.clone() * M31_16.clone()))
                    + (sha256_bit_col125.clone() * M31_32.clone()))
                    + (sha256_bit_col126.clone() * M31_64.clone()))
                    + (sha256_bit_col127.clone() * M31_128.clone()))
                    + (sha256_bit_col128.clone() * M31_256.clone()))
                    + (sha256_bit_col129.clone() * M31_512.clone()))
                    + (sha256_bit_col130.clone() * M31_1024.clone()))
                    + (sha256_bit_col131.clone() * M31_2048.clone()))
                    + (sha256_bit_col132.clone() * M31_4096.clone()))
                    + (sha256_bit_col133.clone() * M31_8192.clone()))
                    + (sha256_bit_col134.clone() * M31_16384.clone()))
                    + (sha256_bit_col135.clone() * M31_32768.clone()))),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col136.clone() * (sha256_bit_col136.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col137.clone() * (sha256_bit_col137.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col138.clone() * (sha256_bit_col138.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col139.clone() * (sha256_bit_col139.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col140.clone() * (sha256_bit_col140.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col141.clone() * (sha256_bit_col141.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col142.clone() * (sha256_bit_col142.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col143.clone() * (sha256_bit_col143.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col144.clone() * (sha256_bit_col144.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col145.clone() * (sha256_bit_col145.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col146.clone() * (sha256_bit_col146.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col147.clone() * (sha256_bit_col147.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col148.clone() * (sha256_bit_col148.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col149.clone() * (sha256_bit_col149.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col150.clone() * (sha256_bit_col150.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col151.clone() * (sha256_bit_col151.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col152.clone() * (sha256_bit_col152.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col153.clone() * (sha256_bit_col153.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col154.clone() * (sha256_bit_col154.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col155.clone() * (sha256_bit_col155.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col156.clone() * (sha256_bit_col156.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col157.clone() * (sha256_bit_col157.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col158.clone() * (sha256_bit_col158.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col159.clone() * (sha256_bit_col159.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col160.clone() * (sha256_bit_col160.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col161.clone() * (sha256_bit_col161.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col162.clone() * (sha256_bit_col162.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col163.clone() * (sha256_bit_col163.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col164.clone() * (sha256_bit_col164.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col165.clone() * (sha256_bit_col165.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col166.clone() * (sha256_bit_col166.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col167.clone() * (sha256_bit_col167.clone() - M31_1.clone())),
        );
        // low limb recomposition.
        eval.add_constraint(
            (input_state_in_4_limb_0_col8.clone()
                - (((((((((((((((sha256_bit_col136.clone()
                    + (sha256_bit_col137.clone() * M31_2.clone()))
                    + (sha256_bit_col138.clone() * M31_4.clone()))
                    + (sha256_bit_col139.clone() * M31_8.clone()))
                    + (sha256_bit_col140.clone() * M31_16.clone()))
                    + (sha256_bit_col141.clone() * M31_32.clone()))
                    + (sha256_bit_col142.clone() * M31_64.clone()))
                    + (sha256_bit_col143.clone() * M31_128.clone()))
                    + (sha256_bit_col144.clone() * M31_256.clone()))
                    + (sha256_bit_col145.clone() * M31_512.clone()))
                    + (sha256_bit_col146.clone() * M31_1024.clone()))
                    + (sha256_bit_col147.clone() * M31_2048.clone()))
                    + (sha256_bit_col148.clone() * M31_4096.clone()))
                    + (sha256_bit_col149.clone() * M31_8192.clone()))
                    + (sha256_bit_col150.clone() * M31_16384.clone()))
                    + (sha256_bit_col151.clone() * M31_32768.clone()))),
        );
        // high limb recomposition.
        eval.add_constraint(
            (input_state_in_4_limb_1_col9.clone()
                - (((((((((((((((sha256_bit_col152.clone()
                    + (sha256_bit_col153.clone() * M31_2.clone()))
                    + (sha256_bit_col154.clone() * M31_4.clone()))
                    + (sha256_bit_col155.clone() * M31_8.clone()))
                    + (sha256_bit_col156.clone() * M31_16.clone()))
                    + (sha256_bit_col157.clone() * M31_32.clone()))
                    + (sha256_bit_col158.clone() * M31_64.clone()))
                    + (sha256_bit_col159.clone() * M31_128.clone()))
                    + (sha256_bit_col160.clone() * M31_256.clone()))
                    + (sha256_bit_col161.clone() * M31_512.clone()))
                    + (sha256_bit_col162.clone() * M31_1024.clone()))
                    + (sha256_bit_col163.clone() * M31_2048.clone()))
                    + (sha256_bit_col164.clone() * M31_4096.clone()))
                    + (sha256_bit_col165.clone() * M31_8192.clone()))
                    + (sha256_bit_col166.clone() * M31_16384.clone()))
                    + (sha256_bit_col167.clone() * M31_32768.clone()))),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col168.clone() * (sha256_bit_col168.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col169.clone() * (sha256_bit_col169.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col170.clone() * (sha256_bit_col170.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col171.clone() * (sha256_bit_col171.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col172.clone() * (sha256_bit_col172.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col173.clone() * (sha256_bit_col173.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col174.clone() * (sha256_bit_col174.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col175.clone() * (sha256_bit_col175.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col176.clone() * (sha256_bit_col176.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col177.clone() * (sha256_bit_col177.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col178.clone() * (sha256_bit_col178.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col179.clone() * (sha256_bit_col179.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col180.clone() * (sha256_bit_col180.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col181.clone() * (sha256_bit_col181.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col182.clone() * (sha256_bit_col182.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col183.clone() * (sha256_bit_col183.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col184.clone() * (sha256_bit_col184.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col185.clone() * (sha256_bit_col185.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col186.clone() * (sha256_bit_col186.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col187.clone() * (sha256_bit_col187.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col188.clone() * (sha256_bit_col188.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col189.clone() * (sha256_bit_col189.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col190.clone() * (sha256_bit_col190.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col191.clone() * (sha256_bit_col191.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col192.clone() * (sha256_bit_col192.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col193.clone() * (sha256_bit_col193.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col194.clone() * (sha256_bit_col194.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col195.clone() * (sha256_bit_col195.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col196.clone() * (sha256_bit_col196.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col197.clone() * (sha256_bit_col197.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col198.clone() * (sha256_bit_col198.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col199.clone() * (sha256_bit_col199.clone() - M31_1.clone())),
        );
        // low limb recomposition.
        eval.add_constraint(
            (input_state_in_5_limb_0_col10.clone()
                - (((((((((((((((sha256_bit_col168.clone()
                    + (sha256_bit_col169.clone() * M31_2.clone()))
                    + (sha256_bit_col170.clone() * M31_4.clone()))
                    + (sha256_bit_col171.clone() * M31_8.clone()))
                    + (sha256_bit_col172.clone() * M31_16.clone()))
                    + (sha256_bit_col173.clone() * M31_32.clone()))
                    + (sha256_bit_col174.clone() * M31_64.clone()))
                    + (sha256_bit_col175.clone() * M31_128.clone()))
                    + (sha256_bit_col176.clone() * M31_256.clone()))
                    + (sha256_bit_col177.clone() * M31_512.clone()))
                    + (sha256_bit_col178.clone() * M31_1024.clone()))
                    + (sha256_bit_col179.clone() * M31_2048.clone()))
                    + (sha256_bit_col180.clone() * M31_4096.clone()))
                    + (sha256_bit_col181.clone() * M31_8192.clone()))
                    + (sha256_bit_col182.clone() * M31_16384.clone()))
                    + (sha256_bit_col183.clone() * M31_32768.clone()))),
        );
        // high limb recomposition.
        eval.add_constraint(
            (input_state_in_5_limb_1_col11.clone()
                - (((((((((((((((sha256_bit_col184.clone()
                    + (sha256_bit_col185.clone() * M31_2.clone()))
                    + (sha256_bit_col186.clone() * M31_4.clone()))
                    + (sha256_bit_col187.clone() * M31_8.clone()))
                    + (sha256_bit_col188.clone() * M31_16.clone()))
                    + (sha256_bit_col189.clone() * M31_32.clone()))
                    + (sha256_bit_col190.clone() * M31_64.clone()))
                    + (sha256_bit_col191.clone() * M31_128.clone()))
                    + (sha256_bit_col192.clone() * M31_256.clone()))
                    + (sha256_bit_col193.clone() * M31_512.clone()))
                    + (sha256_bit_col194.clone() * M31_1024.clone()))
                    + (sha256_bit_col195.clone() * M31_2048.clone()))
                    + (sha256_bit_col196.clone() * M31_4096.clone()))
                    + (sha256_bit_col197.clone() * M31_8192.clone()))
                    + (sha256_bit_col198.clone() * M31_16384.clone()))
                    + (sha256_bit_col199.clone() * M31_32768.clone()))),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col200.clone() * (sha256_bit_col200.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col201.clone() * (sha256_bit_col201.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col202.clone() * (sha256_bit_col202.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col203.clone() * (sha256_bit_col203.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col204.clone() * (sha256_bit_col204.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col205.clone() * (sha256_bit_col205.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col206.clone() * (sha256_bit_col206.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col207.clone() * (sha256_bit_col207.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col208.clone() * (sha256_bit_col208.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col209.clone() * (sha256_bit_col209.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col210.clone() * (sha256_bit_col210.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col211.clone() * (sha256_bit_col211.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col212.clone() * (sha256_bit_col212.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col213.clone() * (sha256_bit_col213.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col214.clone() * (sha256_bit_col214.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col215.clone() * (sha256_bit_col215.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col216.clone() * (sha256_bit_col216.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col217.clone() * (sha256_bit_col217.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col218.clone() * (sha256_bit_col218.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col219.clone() * (sha256_bit_col219.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col220.clone() * (sha256_bit_col220.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col221.clone() * (sha256_bit_col221.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col222.clone() * (sha256_bit_col222.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col223.clone() * (sha256_bit_col223.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col224.clone() * (sha256_bit_col224.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col225.clone() * (sha256_bit_col225.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col226.clone() * (sha256_bit_col226.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col227.clone() * (sha256_bit_col227.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col228.clone() * (sha256_bit_col228.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col229.clone() * (sha256_bit_col229.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col230.clone() * (sha256_bit_col230.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (sha256_bit_col231.clone() * (sha256_bit_col231.clone() - M31_1.clone())),
        );
        // low limb recomposition.
        eval.add_constraint(
            (input_state_in_6_limb_0_col12.clone()
                - (((((((((((((((sha256_bit_col200.clone()
                    + (sha256_bit_col201.clone() * M31_2.clone()))
                    + (sha256_bit_col202.clone() * M31_4.clone()))
                    + (sha256_bit_col203.clone() * M31_8.clone()))
                    + (sha256_bit_col204.clone() * M31_16.clone()))
                    + (sha256_bit_col205.clone() * M31_32.clone()))
                    + (sha256_bit_col206.clone() * M31_64.clone()))
                    + (sha256_bit_col207.clone() * M31_128.clone()))
                    + (sha256_bit_col208.clone() * M31_256.clone()))
                    + (sha256_bit_col209.clone() * M31_512.clone()))
                    + (sha256_bit_col210.clone() * M31_1024.clone()))
                    + (sha256_bit_col211.clone() * M31_2048.clone()))
                    + (sha256_bit_col212.clone() * M31_4096.clone()))
                    + (sha256_bit_col213.clone() * M31_8192.clone()))
                    + (sha256_bit_col214.clone() * M31_16384.clone()))
                    + (sha256_bit_col215.clone() * M31_32768.clone()))),
        );
        // high limb recomposition.
        eval.add_constraint(
            (input_state_in_6_limb_1_col13.clone()
                - (((((((((((((((sha256_bit_col216.clone()
                    + (sha256_bit_col217.clone() * M31_2.clone()))
                    + (sha256_bit_col218.clone() * M31_4.clone()))
                    + (sha256_bit_col219.clone() * M31_8.clone()))
                    + (sha256_bit_col220.clone() * M31_16.clone()))
                    + (sha256_bit_col221.clone() * M31_32.clone()))
                    + (sha256_bit_col222.clone() * M31_64.clone()))
                    + (sha256_bit_col223.clone() * M31_128.clone()))
                    + (sha256_bit_col224.clone() * M31_256.clone()))
                    + (sha256_bit_col225.clone() * M31_512.clone()))
                    + (sha256_bit_col226.clone() * M31_1024.clone()))
                    + (sha256_bit_col227.clone() * M31_2048.clone()))
                    + (sha256_bit_col228.clone() * M31_4096.clone()))
                    + (sha256_bit_col229.clone() * M31_8192.clone()))
                    + (sha256_bit_col230.clone() * M31_16384.clone()))
                    + (sha256_bit_col231.clone() * M31_32768.clone()))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col232.clone() * (sum_bit_col232.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col233.clone() * (sum_bit_col233.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col234.clone() * (sum_bit_col234.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col235.clone() * (sum_bit_col235.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col236.clone() * (sum_bit_col236.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col237.clone() * (sum_bit_col237.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col238.clone() * (sum_bit_col238.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col239.clone() * (sum_bit_col239.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col240.clone() * (sum_bit_col240.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col241.clone() * (sum_bit_col241.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col242.clone() * (sum_bit_col242.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col243.clone() * (sum_bit_col243.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col244.clone() * (sum_bit_col244.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col245.clone() * (sum_bit_col245.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col246.clone() * (sum_bit_col246.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col247.clone() * (sum_bit_col247.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col248.clone() * (carry_lo_bit_col248.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col249.clone() * (carry_lo_bit_col249.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col250.clone() * (carry_lo_bit_col250.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            (((((((input_state_in_3_limb_0_col6.clone()
                + input_state_in_7_limb_0_col14.clone())
                + (((((((((((((((((((sha256_bit_col142.clone()
                    + sha256_bit_col147.clone())
                    + sha256_bit_col161.clone())
                    - (M31_2.clone()
                        * (((sha256_bit_col142.clone()
                            * sha256_bit_col147.clone())
                            + (sha256_bit_col147.clone()
                                * sha256_bit_col161.clone()))
                            + (sha256_bit_col161.clone()
                                * sha256_bit_col142.clone()))))
                    + (((M31_4.clone() * sha256_bit_col142.clone())
                        * sha256_bit_col147.clone())
                        * sha256_bit_col161.clone()))
                    + (((((sha256_bit_col143.clone()
                        + sha256_bit_col148.clone())
                        + sha256_bit_col162.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col143.clone()
                                * sha256_bit_col148.clone())
                                + (sha256_bit_col148.clone()
                                    * sha256_bit_col162.clone()))
                                + (sha256_bit_col162.clone()
                                    * sha256_bit_col143.clone()))))
                        + (((M31_4.clone() * sha256_bit_col143.clone())
                            * sha256_bit_col148.clone())
                            * sha256_bit_col162.clone()))
                        * M31_2.clone()))
                    + (((((sha256_bit_col144.clone()
                        + sha256_bit_col149.clone())
                        + sha256_bit_col163.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col144.clone()
                                * sha256_bit_col149.clone())
                                + (sha256_bit_col149.clone()
                                    * sha256_bit_col163.clone()))
                                + (sha256_bit_col163.clone()
                                    * sha256_bit_col144.clone()))))
                        + (((M31_4.clone() * sha256_bit_col144.clone())
                            * sha256_bit_col149.clone())
                            * sha256_bit_col163.clone()))
                        * M31_4.clone()))
                    + (((((sha256_bit_col145.clone()
                        + sha256_bit_col150.clone())
                        + sha256_bit_col164.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col145.clone()
                                * sha256_bit_col150.clone())
                                + (sha256_bit_col150.clone()
                                    * sha256_bit_col164.clone()))
                                + (sha256_bit_col164.clone()
                                    * sha256_bit_col145.clone()))))
                        + (((M31_4.clone() * sha256_bit_col145.clone())
                            * sha256_bit_col150.clone())
                            * sha256_bit_col164.clone()))
                        * M31_8.clone()))
                    + (((((sha256_bit_col146.clone()
                        + sha256_bit_col151.clone())
                        + sha256_bit_col165.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col146.clone()
                                * sha256_bit_col151.clone())
                                + (sha256_bit_col151.clone()
                                    * sha256_bit_col165.clone()))
                                + (sha256_bit_col165.clone()
                                    * sha256_bit_col146.clone()))))
                        + (((M31_4.clone() * sha256_bit_col146.clone())
                            * sha256_bit_col151.clone())
                            * sha256_bit_col165.clone()))
                        * M31_16.clone()))
                    + (((((sha256_bit_col147.clone()
                        + sha256_bit_col152.clone())
                        + sha256_bit_col166.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col147.clone()
                                * sha256_bit_col152.clone())
                                + (sha256_bit_col152.clone()
                                    * sha256_bit_col166.clone()))
                                + (sha256_bit_col166.clone()
                                    * sha256_bit_col147.clone()))))
                        + (((M31_4.clone() * sha256_bit_col147.clone())
                            * sha256_bit_col152.clone())
                            * sha256_bit_col166.clone()))
                        * M31_32.clone()))
                    + (((((sha256_bit_col148.clone()
                        + sha256_bit_col153.clone())
                        + sha256_bit_col167.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col148.clone()
                                * sha256_bit_col153.clone())
                                + (sha256_bit_col153.clone()
                                    * sha256_bit_col167.clone()))
                                + (sha256_bit_col167.clone()
                                    * sha256_bit_col148.clone()))))
                        + (((M31_4.clone() * sha256_bit_col148.clone())
                            * sha256_bit_col153.clone())
                            * sha256_bit_col167.clone()))
                        * M31_64.clone()))
                    + (((((sha256_bit_col149.clone()
                        + sha256_bit_col154.clone())
                        + sha256_bit_col136.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col149.clone()
                                * sha256_bit_col154.clone())
                                + (sha256_bit_col154.clone()
                                    * sha256_bit_col136.clone()))
                                + (sha256_bit_col136.clone()
                                    * sha256_bit_col149.clone()))))
                        + (((M31_4.clone() * sha256_bit_col149.clone())
                            * sha256_bit_col154.clone())
                            * sha256_bit_col136.clone()))
                        * M31_128.clone()))
                    + (((((sha256_bit_col150.clone() + sha256_bit_col155.clone())
                        + sha256_bit_col137.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col150.clone()
                                * sha256_bit_col155.clone())
                                + (sha256_bit_col155.clone()
                                    * sha256_bit_col137.clone()))
                                + (sha256_bit_col137.clone()
                                    * sha256_bit_col150.clone()))))
                        + (((M31_4.clone() * sha256_bit_col150.clone())
                            * sha256_bit_col155.clone())
                            * sha256_bit_col137.clone()))
                        * M31_256.clone()))
                    + (((((sha256_bit_col151.clone() + sha256_bit_col156.clone())
                        + sha256_bit_col138.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col151.clone()
                                * sha256_bit_col156.clone())
                                + (sha256_bit_col156.clone()
                                    * sha256_bit_col138.clone()))
                                + (sha256_bit_col138.clone()
                                    * sha256_bit_col151.clone()))))
                        + (((M31_4.clone() * sha256_bit_col151.clone())
                            * sha256_bit_col156.clone())
                            * sha256_bit_col138.clone()))
                        * M31_512.clone()))
                    + (((((sha256_bit_col152.clone() + sha256_bit_col157.clone())
                        + sha256_bit_col139.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col152.clone()
                                * sha256_bit_col157.clone())
                                + (sha256_bit_col157.clone()
                                    * sha256_bit_col139.clone()))
                                + (sha256_bit_col139.clone()
                                    * sha256_bit_col152.clone()))))
                        + (((M31_4.clone() * sha256_bit_col152.clone())
                            * sha256_bit_col157.clone())
                            * sha256_bit_col139.clone()))
                        * M31_1024.clone()))
                    + (((((sha256_bit_col153.clone() + sha256_bit_col158.clone())
                        + sha256_bit_col140.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col153.clone()
                                * sha256_bit_col158.clone())
                                + (sha256_bit_col158.clone()
                                    * sha256_bit_col140.clone()))
                                + (sha256_bit_col140.clone()
                                    * sha256_bit_col153.clone()))))
                        + (((M31_4.clone() * sha256_bit_col153.clone())
                            * sha256_bit_col158.clone())
                            * sha256_bit_col140.clone()))
                        * M31_2048.clone()))
                    + (((((sha256_bit_col154.clone() + sha256_bit_col159.clone())
                        + sha256_bit_col141.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col154.clone()
                                * sha256_bit_col159.clone())
                                + (sha256_bit_col159.clone()
                                    * sha256_bit_col141.clone()))
                                + (sha256_bit_col141.clone()
                                    * sha256_bit_col154.clone()))))
                        + (((M31_4.clone() * sha256_bit_col154.clone())
                            * sha256_bit_col159.clone())
                            * sha256_bit_col141.clone()))
                        * M31_4096.clone()))
                    + (((((sha256_bit_col155.clone() + sha256_bit_col160.clone())
                        + sha256_bit_col142.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col155.clone()
                                * sha256_bit_col160.clone())
                                + (sha256_bit_col160.clone()
                                    * sha256_bit_col142.clone()))
                                + (sha256_bit_col142.clone()
                                    * sha256_bit_col155.clone()))))
                        + (((M31_4.clone() * sha256_bit_col155.clone())
                            * sha256_bit_col160.clone())
                            * sha256_bit_col142.clone()))
                        * M31_8192.clone()))
                    + (((((sha256_bit_col156.clone() + sha256_bit_col161.clone())
                        + sha256_bit_col143.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col156.clone()
                                * sha256_bit_col161.clone())
                                + (sha256_bit_col161.clone()
                                    * sha256_bit_col143.clone()))
                                + (sha256_bit_col143.clone()
                                    * sha256_bit_col156.clone()))))
                        + (((M31_4.clone() * sha256_bit_col156.clone())
                            * sha256_bit_col161.clone())
                            * sha256_bit_col143.clone()))
                        * M31_16384.clone()))
                    + (((((sha256_bit_col157.clone() + sha256_bit_col162.clone())
                        + sha256_bit_col144.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col157.clone()
                                * sha256_bit_col162.clone())
                                + (sha256_bit_col162.clone()
                                    * sha256_bit_col144.clone()))
                                + (sha256_bit_col144.clone()
                                    * sha256_bit_col157.clone()))))
                        + (((M31_4.clone() * sha256_bit_col157.clone())
                            * sha256_bit_col162.clone())
                            * sha256_bit_col144.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col200.clone()
                    + (sha256_bit_col136.clone()
                        * (sha256_bit_col168.clone()
                            - sha256_bit_col200.clone())))
                    + ((sha256_bit_col201.clone()
                        + (sha256_bit_col137.clone()
                            * (sha256_bit_col169.clone()
                                - sha256_bit_col201.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col202.clone()
                        + (sha256_bit_col138.clone()
                            * (sha256_bit_col170.clone()
                                - sha256_bit_col202.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col203.clone()
                        + (sha256_bit_col139.clone()
                            * (sha256_bit_col171.clone()
                                - sha256_bit_col203.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col204.clone()
                        + (sha256_bit_col140.clone()
                            * (sha256_bit_col172.clone()
                                - sha256_bit_col204.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col205.clone()
                        + (sha256_bit_col141.clone()
                            * (sha256_bit_col173.clone()
                                - sha256_bit_col205.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col206.clone()
                        + (sha256_bit_col142.clone()
                            * (sha256_bit_col174.clone()
                                - sha256_bit_col206.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col207.clone()
                        + (sha256_bit_col143.clone()
                            * (sha256_bit_col175.clone()
                                - sha256_bit_col207.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col208.clone()
                        + (sha256_bit_col144.clone()
                            * (sha256_bit_col176.clone()
                                - sha256_bit_col208.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col209.clone()
                        + (sha256_bit_col145.clone()
                            * (sha256_bit_col177.clone()
                                - sha256_bit_col209.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col210.clone()
                        + (sha256_bit_col146.clone()
                            * (sha256_bit_col178.clone() - sha256_bit_col210.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col211.clone()
                        + (sha256_bit_col147.clone()
                            * (sha256_bit_col179.clone() - sha256_bit_col211.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col212.clone()
                        + (sha256_bit_col148.clone()
                            * (sha256_bit_col180.clone() - sha256_bit_col212.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col213.clone()
                        + (sha256_bit_col149.clone()
                            * (sha256_bit_col181.clone() - sha256_bit_col213.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col214.clone()
                        + (sha256_bit_col150.clone()
                            * (sha256_bit_col182.clone() - sha256_bit_col214.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col215.clone()
                        + (sha256_bit_col151.clone()
                            * (sha256_bit_col183.clone() - sha256_bit_col215.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_lo_0.clone())
                + input_w_0_limb_0_col16.clone())
                - (((((((((((((((sum_bit_col232.clone()
                    + (sum_bit_col233.clone() * M31_2.clone()))
                    + (sum_bit_col234.clone() * M31_4.clone()))
                    + (sum_bit_col235.clone() * M31_8.clone()))
                    + (sum_bit_col236.clone() * M31_16.clone()))
                    + (sum_bit_col237.clone() * M31_32.clone()))
                    + (sum_bit_col238.clone() * M31_64.clone()))
                    + (sum_bit_col239.clone() * M31_128.clone()))
                    + (sum_bit_col240.clone() * M31_256.clone()))
                    + (sum_bit_col241.clone() * M31_512.clone()))
                    + (sum_bit_col242.clone() * M31_1024.clone()))
                    + (sum_bit_col243.clone() * M31_2048.clone()))
                    + (sum_bit_col244.clone() * M31_4096.clone()))
                    + (sum_bit_col245.clone() * M31_8192.clone()))
                    + (sum_bit_col246.clone() * M31_16384.clone()))
                    + (sum_bit_col247.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_lo_bit_col248.clone()
                        + (carry_lo_bit_col249.clone() * M31_2.clone()))
                        + (carry_lo_bit_col250.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col251.clone() * (sum_bit_col251.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col252.clone() * (sum_bit_col252.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col253.clone() * (sum_bit_col253.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col254.clone() * (sum_bit_col254.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col255.clone() * (sum_bit_col255.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col256.clone() * (sum_bit_col256.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col257.clone() * (sum_bit_col257.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col258.clone() * (sum_bit_col258.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col259.clone() * (sum_bit_col259.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col260.clone() * (sum_bit_col260.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col261.clone() * (sum_bit_col261.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col262.clone() * (sum_bit_col262.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col263.clone() * (sum_bit_col263.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col264.clone() * (sum_bit_col264.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col265.clone() * (sum_bit_col265.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col266.clone() * (sum_bit_col266.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col267.clone() * (carry_hi_bit_col267.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col268.clone() * (carry_hi_bit_col268.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col269.clone() * (carry_hi_bit_col269.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            ((((((((input_state_in_3_limb_1_col7.clone()
                + input_state_in_7_limb_1_col15.clone())
                + (((((((((((((((((((sha256_bit_col158.clone()
                    + sha256_bit_col163.clone())
                    + sha256_bit_col145.clone())
                    - (M31_2.clone()
                        * (((sha256_bit_col158.clone()
                            * sha256_bit_col163.clone())
                            + (sha256_bit_col163.clone()
                                * sha256_bit_col145.clone()))
                            + (sha256_bit_col145.clone()
                                * sha256_bit_col158.clone()))))
                    + (((M31_4.clone() * sha256_bit_col158.clone())
                        * sha256_bit_col163.clone())
                        * sha256_bit_col145.clone()))
                    + (((((sha256_bit_col159.clone()
                        + sha256_bit_col164.clone())
                        + sha256_bit_col146.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col159.clone()
                                * sha256_bit_col164.clone())
                                + (sha256_bit_col164.clone()
                                    * sha256_bit_col146.clone()))
                                + (sha256_bit_col146.clone()
                                    * sha256_bit_col159.clone()))))
                        + (((M31_4.clone() * sha256_bit_col159.clone())
                            * sha256_bit_col164.clone())
                            * sha256_bit_col146.clone()))
                        * M31_2.clone()))
                    + (((((sha256_bit_col160.clone()
                        + sha256_bit_col165.clone())
                        + sha256_bit_col147.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col160.clone()
                                * sha256_bit_col165.clone())
                                + (sha256_bit_col165.clone()
                                    * sha256_bit_col147.clone()))
                                + (sha256_bit_col147.clone()
                                    * sha256_bit_col160.clone()))))
                        + (((M31_4.clone() * sha256_bit_col160.clone())
                            * sha256_bit_col165.clone())
                            * sha256_bit_col147.clone()))
                        * M31_4.clone()))
                    + (((((sha256_bit_col161.clone()
                        + sha256_bit_col166.clone())
                        + sha256_bit_col148.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col161.clone()
                                * sha256_bit_col166.clone())
                                + (sha256_bit_col166.clone()
                                    * sha256_bit_col148.clone()))
                                + (sha256_bit_col148.clone()
                                    * sha256_bit_col161.clone()))))
                        + (((M31_4.clone() * sha256_bit_col161.clone())
                            * sha256_bit_col166.clone())
                            * sha256_bit_col148.clone()))
                        * M31_8.clone()))
                    + (((((sha256_bit_col162.clone()
                        + sha256_bit_col167.clone())
                        + sha256_bit_col149.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col162.clone()
                                * sha256_bit_col167.clone())
                                + (sha256_bit_col167.clone()
                                    * sha256_bit_col149.clone()))
                                + (sha256_bit_col149.clone()
                                    * sha256_bit_col162.clone()))))
                        + (((M31_4.clone() * sha256_bit_col162.clone())
                            * sha256_bit_col167.clone())
                            * sha256_bit_col149.clone()))
                        * M31_16.clone()))
                    + (((((sha256_bit_col163.clone()
                        + sha256_bit_col136.clone())
                        + sha256_bit_col150.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col163.clone()
                                * sha256_bit_col136.clone())
                                + (sha256_bit_col136.clone()
                                    * sha256_bit_col150.clone()))
                                + (sha256_bit_col150.clone()
                                    * sha256_bit_col163.clone()))))
                        + (((M31_4.clone() * sha256_bit_col163.clone())
                            * sha256_bit_col136.clone())
                            * sha256_bit_col150.clone()))
                        * M31_32.clone()))
                    + (((((sha256_bit_col164.clone()
                        + sha256_bit_col137.clone())
                        + sha256_bit_col151.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col164.clone()
                                * sha256_bit_col137.clone())
                                + (sha256_bit_col137.clone()
                                    * sha256_bit_col151.clone()))
                                + (sha256_bit_col151.clone()
                                    * sha256_bit_col164.clone()))))
                        + (((M31_4.clone() * sha256_bit_col164.clone())
                            * sha256_bit_col137.clone())
                            * sha256_bit_col151.clone()))
                        * M31_64.clone()))
                    + (((((sha256_bit_col165.clone()
                        + sha256_bit_col138.clone())
                        + sha256_bit_col152.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col165.clone()
                                * sha256_bit_col138.clone())
                                + (sha256_bit_col138.clone()
                                    * sha256_bit_col152.clone()))
                                + (sha256_bit_col152.clone()
                                    * sha256_bit_col165.clone()))))
                        + (((M31_4.clone() * sha256_bit_col165.clone())
                            * sha256_bit_col138.clone())
                            * sha256_bit_col152.clone()))
                        * M31_128.clone()))
                    + (((((sha256_bit_col166.clone()
                        + sha256_bit_col139.clone())
                        + sha256_bit_col153.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col166.clone()
                                * sha256_bit_col139.clone())
                                + (sha256_bit_col139.clone()
                                    * sha256_bit_col153.clone()))
                                + (sha256_bit_col153.clone()
                                    * sha256_bit_col166.clone()))))
                        + (((M31_4.clone() * sha256_bit_col166.clone())
                            * sha256_bit_col139.clone())
                            * sha256_bit_col153.clone()))
                        * M31_256.clone()))
                    + (((((sha256_bit_col167.clone() + sha256_bit_col140.clone())
                        + sha256_bit_col154.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col167.clone()
                                * sha256_bit_col140.clone())
                                + (sha256_bit_col140.clone()
                                    * sha256_bit_col154.clone()))
                                + (sha256_bit_col154.clone()
                                    * sha256_bit_col167.clone()))))
                        + (((M31_4.clone() * sha256_bit_col167.clone())
                            * sha256_bit_col140.clone())
                            * sha256_bit_col154.clone()))
                        * M31_512.clone()))
                    + (((((sha256_bit_col136.clone() + sha256_bit_col141.clone())
                        + sha256_bit_col155.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col136.clone()
                                * sha256_bit_col141.clone())
                                + (sha256_bit_col141.clone()
                                    * sha256_bit_col155.clone()))
                                + (sha256_bit_col155.clone()
                                    * sha256_bit_col136.clone()))))
                        + (((M31_4.clone() * sha256_bit_col136.clone())
                            * sha256_bit_col141.clone())
                            * sha256_bit_col155.clone()))
                        * M31_1024.clone()))
                    + (((((sha256_bit_col137.clone() + sha256_bit_col142.clone())
                        + sha256_bit_col156.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col137.clone()
                                * sha256_bit_col142.clone())
                                + (sha256_bit_col142.clone()
                                    * sha256_bit_col156.clone()))
                                + (sha256_bit_col156.clone()
                                    * sha256_bit_col137.clone()))))
                        + (((M31_4.clone() * sha256_bit_col137.clone())
                            * sha256_bit_col142.clone())
                            * sha256_bit_col156.clone()))
                        * M31_2048.clone()))
                    + (((((sha256_bit_col138.clone() + sha256_bit_col143.clone())
                        + sha256_bit_col157.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col138.clone()
                                * sha256_bit_col143.clone())
                                + (sha256_bit_col143.clone()
                                    * sha256_bit_col157.clone()))
                                + (sha256_bit_col157.clone()
                                    * sha256_bit_col138.clone()))))
                        + (((M31_4.clone() * sha256_bit_col138.clone())
                            * sha256_bit_col143.clone())
                            * sha256_bit_col157.clone()))
                        * M31_4096.clone()))
                    + (((((sha256_bit_col139.clone() + sha256_bit_col144.clone())
                        + sha256_bit_col158.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col139.clone()
                                * sha256_bit_col144.clone())
                                + (sha256_bit_col144.clone()
                                    * sha256_bit_col158.clone()))
                                + (sha256_bit_col158.clone()
                                    * sha256_bit_col139.clone()))))
                        + (((M31_4.clone() * sha256_bit_col139.clone())
                            * sha256_bit_col144.clone())
                            * sha256_bit_col158.clone()))
                        * M31_8192.clone()))
                    + (((((sha256_bit_col140.clone() + sha256_bit_col145.clone())
                        + sha256_bit_col159.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col140.clone()
                                * sha256_bit_col145.clone())
                                + (sha256_bit_col145.clone()
                                    * sha256_bit_col159.clone()))
                                + (sha256_bit_col159.clone()
                                    * sha256_bit_col140.clone()))))
                        + (((M31_4.clone() * sha256_bit_col140.clone())
                            * sha256_bit_col145.clone())
                            * sha256_bit_col159.clone()))
                        * M31_16384.clone()))
                    + (((((sha256_bit_col141.clone() + sha256_bit_col146.clone())
                        + sha256_bit_col160.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col141.clone()
                                * sha256_bit_col146.clone())
                                + (sha256_bit_col146.clone()
                                    * sha256_bit_col160.clone()))
                                + (sha256_bit_col160.clone()
                                    * sha256_bit_col141.clone()))))
                        + (((M31_4.clone() * sha256_bit_col141.clone())
                            * sha256_bit_col146.clone())
                            * sha256_bit_col160.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col216.clone()
                    + (sha256_bit_col152.clone()
                        * (sha256_bit_col184.clone()
                            - sha256_bit_col216.clone())))
                    + ((sha256_bit_col217.clone()
                        + (sha256_bit_col153.clone()
                            * (sha256_bit_col185.clone()
                                - sha256_bit_col217.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col218.clone()
                        + (sha256_bit_col154.clone()
                            * (sha256_bit_col186.clone()
                                - sha256_bit_col218.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col219.clone()
                        + (sha256_bit_col155.clone()
                            * (sha256_bit_col187.clone()
                                - sha256_bit_col219.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col220.clone()
                        + (sha256_bit_col156.clone()
                            * (sha256_bit_col188.clone()
                                - sha256_bit_col220.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col221.clone()
                        + (sha256_bit_col157.clone()
                            * (sha256_bit_col189.clone()
                                - sha256_bit_col221.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col222.clone()
                        + (sha256_bit_col158.clone()
                            * (sha256_bit_col190.clone()
                                - sha256_bit_col222.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col223.clone()
                        + (sha256_bit_col159.clone()
                            * (sha256_bit_col191.clone()
                                - sha256_bit_col223.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col224.clone()
                        + (sha256_bit_col160.clone()
                            * (sha256_bit_col192.clone()
                                - sha256_bit_col224.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col225.clone()
                        + (sha256_bit_col161.clone()
                            * (sha256_bit_col193.clone()
                                - sha256_bit_col225.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col226.clone()
                        + (sha256_bit_col162.clone()
                            * (sha256_bit_col194.clone()
                                - sha256_bit_col226.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col227.clone()
                        + (sha256_bit_col163.clone()
                            * (sha256_bit_col195.clone() - sha256_bit_col227.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col228.clone()
                        + (sha256_bit_col164.clone()
                            * (sha256_bit_col196.clone() - sha256_bit_col228.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col229.clone()
                        + (sha256_bit_col165.clone()
                            * (sha256_bit_col197.clone() - sha256_bit_col229.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col230.clone()
                        + (sha256_bit_col166.clone()
                            * (sha256_bit_col198.clone() - sha256_bit_col230.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col231.clone()
                        + (sha256_bit_col167.clone()
                            * (sha256_bit_col199.clone() - sha256_bit_col231.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_hi_0.clone())
                + input_w_0_limb_1_col17.clone())
                + ((carry_lo_bit_col248.clone()
                    + (carry_lo_bit_col249.clone() * M31_2.clone()))
                    + (carry_lo_bit_col250.clone() * M31_4.clone())))
                - (((((((((((((((sum_bit_col251.clone()
                    + (sum_bit_col252.clone() * M31_2.clone()))
                    + (sum_bit_col253.clone() * M31_4.clone()))
                    + (sum_bit_col254.clone() * M31_8.clone()))
                    + (sum_bit_col255.clone() * M31_16.clone()))
                    + (sum_bit_col256.clone() * M31_32.clone()))
                    + (sum_bit_col257.clone() * M31_64.clone()))
                    + (sum_bit_col258.clone() * M31_128.clone()))
                    + (sum_bit_col259.clone() * M31_256.clone()))
                    + (sum_bit_col260.clone() * M31_512.clone()))
                    + (sum_bit_col261.clone() * M31_1024.clone()))
                    + (sum_bit_col262.clone() * M31_2048.clone()))
                    + (sum_bit_col263.clone() * M31_4096.clone()))
                    + (sum_bit_col264.clone() * M31_8192.clone()))
                    + (sum_bit_col265.clone() * M31_16384.clone()))
                    + (sum_bit_col266.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_hi_bit_col267.clone()
                        + (carry_hi_bit_col268.clone() * M31_2.clone()))
                        + (carry_hi_bit_col269.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col270.clone() * (sum_bit_col270.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col271.clone() * (sum_bit_col271.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col272.clone() * (sum_bit_col272.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col273.clone() * (sum_bit_col273.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col274.clone() * (sum_bit_col274.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col275.clone() * (sum_bit_col275.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col276.clone() * (sum_bit_col276.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col277.clone() * (sum_bit_col277.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col278.clone() * (sum_bit_col278.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col279.clone() * (sum_bit_col279.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col280.clone() * (sum_bit_col280.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col281.clone() * (sum_bit_col281.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col282.clone() * (sum_bit_col282.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col283.clone() * (sum_bit_col283.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col284.clone() * (sum_bit_col284.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col285.clone() * (sum_bit_col285.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col286.clone() * (carry_lo_bit_col286.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col287.clone() * (carry_lo_bit_col287.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col288.clone() * (carry_lo_bit_col288.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            ((((((((input_state_in_7_limb_0_col14.clone()
                + (((((((((((((((((((sha256_bit_col142.clone()
                    + sha256_bit_col147.clone())
                    + sha256_bit_col161.clone())
                    - (M31_2.clone()
                        * (((sha256_bit_col142.clone()
                            * sha256_bit_col147.clone())
                            + (sha256_bit_col147.clone()
                                * sha256_bit_col161.clone()))
                            + (sha256_bit_col161.clone()
                                * sha256_bit_col142.clone()))))
                    + (((M31_4.clone() * sha256_bit_col142.clone())
                        * sha256_bit_col147.clone())
                        * sha256_bit_col161.clone()))
                    + (((((sha256_bit_col143.clone()
                        + sha256_bit_col148.clone())
                        + sha256_bit_col162.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col143.clone()
                                * sha256_bit_col148.clone())
                                + (sha256_bit_col148.clone()
                                    * sha256_bit_col162.clone()))
                                + (sha256_bit_col162.clone()
                                    * sha256_bit_col143.clone()))))
                        + (((M31_4.clone() * sha256_bit_col143.clone())
                            * sha256_bit_col148.clone())
                            * sha256_bit_col162.clone()))
                        * M31_2.clone()))
                    + (((((sha256_bit_col144.clone()
                        + sha256_bit_col149.clone())
                        + sha256_bit_col163.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col144.clone()
                                * sha256_bit_col149.clone())
                                + (sha256_bit_col149.clone()
                                    * sha256_bit_col163.clone()))
                                + (sha256_bit_col163.clone()
                                    * sha256_bit_col144.clone()))))
                        + (((M31_4.clone() * sha256_bit_col144.clone())
                            * sha256_bit_col149.clone())
                            * sha256_bit_col163.clone()))
                        * M31_4.clone()))
                    + (((((sha256_bit_col145.clone()
                        + sha256_bit_col150.clone())
                        + sha256_bit_col164.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col145.clone()
                                * sha256_bit_col150.clone())
                                + (sha256_bit_col150.clone()
                                    * sha256_bit_col164.clone()))
                                + (sha256_bit_col164.clone()
                                    * sha256_bit_col145.clone()))))
                        + (((M31_4.clone() * sha256_bit_col145.clone())
                            * sha256_bit_col150.clone())
                            * sha256_bit_col164.clone()))
                        * M31_8.clone()))
                    + (((((sha256_bit_col146.clone()
                        + sha256_bit_col151.clone())
                        + sha256_bit_col165.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col146.clone()
                                * sha256_bit_col151.clone())
                                + (sha256_bit_col151.clone()
                                    * sha256_bit_col165.clone()))
                                + (sha256_bit_col165.clone()
                                    * sha256_bit_col146.clone()))))
                        + (((M31_4.clone() * sha256_bit_col146.clone())
                            * sha256_bit_col151.clone())
                            * sha256_bit_col165.clone()))
                        * M31_16.clone()))
                    + (((((sha256_bit_col147.clone()
                        + sha256_bit_col152.clone())
                        + sha256_bit_col166.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col147.clone()
                                * sha256_bit_col152.clone())
                                + (sha256_bit_col152.clone()
                                    * sha256_bit_col166.clone()))
                                + (sha256_bit_col166.clone()
                                    * sha256_bit_col147.clone()))))
                        + (((M31_4.clone() * sha256_bit_col147.clone())
                            * sha256_bit_col152.clone())
                            * sha256_bit_col166.clone()))
                        * M31_32.clone()))
                    + (((((sha256_bit_col148.clone()
                        + sha256_bit_col153.clone())
                        + sha256_bit_col167.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col148.clone()
                                * sha256_bit_col153.clone())
                                + (sha256_bit_col153.clone()
                                    * sha256_bit_col167.clone()))
                                + (sha256_bit_col167.clone()
                                    * sha256_bit_col148.clone()))))
                        + (((M31_4.clone() * sha256_bit_col148.clone())
                            * sha256_bit_col153.clone())
                            * sha256_bit_col167.clone()))
                        * M31_64.clone()))
                    + (((((sha256_bit_col149.clone()
                        + sha256_bit_col154.clone())
                        + sha256_bit_col136.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col149.clone()
                                * sha256_bit_col154.clone())
                                + (sha256_bit_col154.clone()
                                    * sha256_bit_col136.clone()))
                                + (sha256_bit_col136.clone()
                                    * sha256_bit_col149.clone()))))
                        + (((M31_4.clone() * sha256_bit_col149.clone())
                            * sha256_bit_col154.clone())
                            * sha256_bit_col136.clone()))
                        * M31_128.clone()))
                    + (((((sha256_bit_col150.clone()
                        + sha256_bit_col155.clone())
                        + sha256_bit_col137.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col150.clone()
                                * sha256_bit_col155.clone())
                                + (sha256_bit_col155.clone()
                                    * sha256_bit_col137.clone()))
                                + (sha256_bit_col137.clone()
                                    * sha256_bit_col150.clone()))))
                        + (((M31_4.clone() * sha256_bit_col150.clone())
                            * sha256_bit_col155.clone())
                            * sha256_bit_col137.clone()))
                        * M31_256.clone()))
                    + (((((sha256_bit_col151.clone()
                        + sha256_bit_col156.clone())
                        + sha256_bit_col138.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col151.clone()
                                * sha256_bit_col156.clone())
                                + (sha256_bit_col156.clone()
                                    * sha256_bit_col138.clone()))
                                + (sha256_bit_col138.clone()
                                    * sha256_bit_col151.clone()))))
                        + (((M31_4.clone() * sha256_bit_col151.clone())
                            * sha256_bit_col156.clone())
                            * sha256_bit_col138.clone()))
                        * M31_512.clone()))
                    + (((((sha256_bit_col152.clone() + sha256_bit_col157.clone())
                        + sha256_bit_col139.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col152.clone()
                                * sha256_bit_col157.clone())
                                + (sha256_bit_col157.clone()
                                    * sha256_bit_col139.clone()))
                                + (sha256_bit_col139.clone()
                                    * sha256_bit_col152.clone()))))
                        + (((M31_4.clone() * sha256_bit_col152.clone())
                            * sha256_bit_col157.clone())
                            * sha256_bit_col139.clone()))
                        * M31_1024.clone()))
                    + (((((sha256_bit_col153.clone() + sha256_bit_col158.clone())
                        + sha256_bit_col140.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col153.clone()
                                * sha256_bit_col158.clone())
                                + (sha256_bit_col158.clone()
                                    * sha256_bit_col140.clone()))
                                + (sha256_bit_col140.clone()
                                    * sha256_bit_col153.clone()))))
                        + (((M31_4.clone() * sha256_bit_col153.clone())
                            * sha256_bit_col158.clone())
                            * sha256_bit_col140.clone()))
                        * M31_2048.clone()))
                    + (((((sha256_bit_col154.clone() + sha256_bit_col159.clone())
                        + sha256_bit_col141.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col154.clone()
                                * sha256_bit_col159.clone())
                                + (sha256_bit_col159.clone()
                                    * sha256_bit_col141.clone()))
                                + (sha256_bit_col141.clone()
                                    * sha256_bit_col154.clone()))))
                        + (((M31_4.clone() * sha256_bit_col154.clone())
                            * sha256_bit_col159.clone())
                            * sha256_bit_col141.clone()))
                        * M31_4096.clone()))
                    + (((((sha256_bit_col155.clone() + sha256_bit_col160.clone())
                        + sha256_bit_col142.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col155.clone()
                                * sha256_bit_col160.clone())
                                + (sha256_bit_col160.clone()
                                    * sha256_bit_col142.clone()))
                                + (sha256_bit_col142.clone()
                                    * sha256_bit_col155.clone()))))
                        + (((M31_4.clone() * sha256_bit_col155.clone())
                            * sha256_bit_col160.clone())
                            * sha256_bit_col142.clone()))
                        * M31_8192.clone()))
                    + (((((sha256_bit_col156.clone() + sha256_bit_col161.clone())
                        + sha256_bit_col143.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col156.clone()
                                * sha256_bit_col161.clone())
                                + (sha256_bit_col161.clone()
                                    * sha256_bit_col143.clone()))
                                + (sha256_bit_col143.clone()
                                    * sha256_bit_col156.clone()))))
                        + (((M31_4.clone() * sha256_bit_col156.clone())
                            * sha256_bit_col161.clone())
                            * sha256_bit_col143.clone()))
                        * M31_16384.clone()))
                    + (((((sha256_bit_col157.clone() + sha256_bit_col162.clone())
                        + sha256_bit_col144.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col157.clone()
                                * sha256_bit_col162.clone())
                                + (sha256_bit_col162.clone()
                                    * sha256_bit_col144.clone()))
                                + (sha256_bit_col144.clone()
                                    * sha256_bit_col157.clone()))))
                        + (((M31_4.clone() * sha256_bit_col157.clone())
                            * sha256_bit_col162.clone())
                            * sha256_bit_col144.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col200.clone()
                    + (sha256_bit_col136.clone()
                        * (sha256_bit_col168.clone()
                            - sha256_bit_col200.clone())))
                    + ((sha256_bit_col201.clone()
                        + (sha256_bit_col137.clone()
                            * (sha256_bit_col169.clone()
                                - sha256_bit_col201.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col202.clone()
                        + (sha256_bit_col138.clone()
                            * (sha256_bit_col170.clone()
                                - sha256_bit_col202.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col203.clone()
                        + (sha256_bit_col139.clone()
                            * (sha256_bit_col171.clone()
                                - sha256_bit_col203.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col204.clone()
                        + (sha256_bit_col140.clone()
                            * (sha256_bit_col172.clone()
                                - sha256_bit_col204.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col205.clone()
                        + (sha256_bit_col141.clone()
                            * (sha256_bit_col173.clone()
                                - sha256_bit_col205.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col206.clone()
                        + (sha256_bit_col142.clone()
                            * (sha256_bit_col174.clone()
                                - sha256_bit_col206.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col207.clone()
                        + (sha256_bit_col143.clone()
                            * (sha256_bit_col175.clone()
                                - sha256_bit_col207.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col208.clone()
                        + (sha256_bit_col144.clone()
                            * (sha256_bit_col176.clone()
                                - sha256_bit_col208.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col209.clone()
                        + (sha256_bit_col145.clone()
                            * (sha256_bit_col177.clone()
                                - sha256_bit_col209.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col210.clone()
                        + (sha256_bit_col146.clone()
                            * (sha256_bit_col178.clone()
                                - sha256_bit_col210.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col211.clone()
                        + (sha256_bit_col147.clone()
                            * (sha256_bit_col179.clone()
                                - sha256_bit_col211.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col212.clone()
                        + (sha256_bit_col148.clone()
                            * (sha256_bit_col180.clone() - sha256_bit_col212.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col213.clone()
                        + (sha256_bit_col149.clone()
                            * (sha256_bit_col181.clone() - sha256_bit_col213.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col214.clone()
                        + (sha256_bit_col150.clone()
                            * (sha256_bit_col182.clone() - sha256_bit_col214.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col215.clone()
                        + (sha256_bit_col151.clone()
                            * (sha256_bit_col183.clone() - sha256_bit_col215.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_lo_0.clone())
                + input_w_0_limb_0_col16.clone())
                + (((((((((((((((((((sha256_bit_col42.clone()
                    + sha256_bit_col53.clone())
                    + sha256_bit_col62.clone())
                    - (M31_2.clone()
                        * (((sha256_bit_col42.clone()
                            * sha256_bit_col53.clone())
                            + (sha256_bit_col53.clone()
                                * sha256_bit_col62.clone()))
                            + (sha256_bit_col62.clone()
                                * sha256_bit_col42.clone()))))
                    + (((M31_4.clone() * sha256_bit_col42.clone())
                        * sha256_bit_col53.clone())
                        * sha256_bit_col62.clone()))
                    + (((((sha256_bit_col43.clone()
                        + sha256_bit_col54.clone())
                        + sha256_bit_col63.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col43.clone()
                                * sha256_bit_col54.clone())
                                + (sha256_bit_col54.clone()
                                    * sha256_bit_col63.clone()))
                                + (sha256_bit_col63.clone()
                                    * sha256_bit_col43.clone()))))
                        + (((M31_4.clone() * sha256_bit_col43.clone())
                            * sha256_bit_col54.clone())
                            * sha256_bit_col63.clone()))
                        * M31_2.clone()))
                    + (((((sha256_bit_col44.clone()
                        + sha256_bit_col55.clone())
                        + sha256_bit_col64.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col44.clone()
                                * sha256_bit_col55.clone())
                                + (sha256_bit_col55.clone()
                                    * sha256_bit_col64.clone()))
                                + (sha256_bit_col64.clone()
                                    * sha256_bit_col44.clone()))))
                        + (((M31_4.clone() * sha256_bit_col44.clone())
                            * sha256_bit_col55.clone())
                            * sha256_bit_col64.clone()))
                        * M31_4.clone()))
                    + (((((sha256_bit_col45.clone()
                        + sha256_bit_col56.clone())
                        + sha256_bit_col65.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col45.clone()
                                * sha256_bit_col56.clone())
                                + (sha256_bit_col56.clone()
                                    * sha256_bit_col65.clone()))
                                + (sha256_bit_col65.clone()
                                    * sha256_bit_col45.clone()))))
                        + (((M31_4.clone() * sha256_bit_col45.clone())
                            * sha256_bit_col56.clone())
                            * sha256_bit_col65.clone()))
                        * M31_8.clone()))
                    + (((((sha256_bit_col46.clone() + sha256_bit_col57.clone())
                        + sha256_bit_col66.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col46.clone()
                                * sha256_bit_col57.clone())
                                + (sha256_bit_col57.clone()
                                    * sha256_bit_col66.clone()))
                                + (sha256_bit_col66.clone()
                                    * sha256_bit_col46.clone()))))
                        + (((M31_4.clone() * sha256_bit_col46.clone())
                            * sha256_bit_col57.clone())
                            * sha256_bit_col66.clone()))
                        * M31_16.clone()))
                    + (((((sha256_bit_col47.clone() + sha256_bit_col58.clone())
                        + sha256_bit_col67.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col47.clone()
                                * sha256_bit_col58.clone())
                                + (sha256_bit_col58.clone()
                                    * sha256_bit_col67.clone()))
                                + (sha256_bit_col67.clone()
                                    * sha256_bit_col47.clone()))))
                        + (((M31_4.clone() * sha256_bit_col47.clone())
                            * sha256_bit_col58.clone())
                            * sha256_bit_col67.clone()))
                        * M31_32.clone()))
                    + (((((sha256_bit_col48.clone() + sha256_bit_col59.clone())
                        + sha256_bit_col68.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col48.clone()
                                * sha256_bit_col59.clone())
                                + (sha256_bit_col59.clone()
                                    * sha256_bit_col68.clone()))
                                + (sha256_bit_col68.clone()
                                    * sha256_bit_col48.clone()))))
                        + (((M31_4.clone() * sha256_bit_col48.clone())
                            * sha256_bit_col59.clone())
                            * sha256_bit_col68.clone()))
                        * M31_64.clone()))
                    + (((((sha256_bit_col49.clone() + sha256_bit_col60.clone())
                        + sha256_bit_col69.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col49.clone()
                                * sha256_bit_col60.clone())
                                + (sha256_bit_col60.clone()
                                    * sha256_bit_col69.clone()))
                                + (sha256_bit_col69.clone()
                                    * sha256_bit_col49.clone()))))
                        + (((M31_4.clone() * sha256_bit_col49.clone())
                            * sha256_bit_col60.clone())
                            * sha256_bit_col69.clone()))
                        * M31_128.clone()))
                    + (((((sha256_bit_col50.clone() + sha256_bit_col61.clone())
                        + sha256_bit_col70.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col50.clone()
                                * sha256_bit_col61.clone())
                                + (sha256_bit_col61.clone()
                                    * sha256_bit_col70.clone()))
                                + (sha256_bit_col70.clone()
                                    * sha256_bit_col50.clone()))))
                        + (((M31_4.clone() * sha256_bit_col50.clone())
                            * sha256_bit_col61.clone())
                            * sha256_bit_col70.clone()))
                        * M31_256.clone()))
                    + (((((sha256_bit_col51.clone() + sha256_bit_col62.clone())
                        + sha256_bit_col71.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col51.clone()
                                * sha256_bit_col62.clone())
                                + (sha256_bit_col62.clone()
                                    * sha256_bit_col71.clone()))
                                + (sha256_bit_col71.clone()
                                    * sha256_bit_col51.clone()))))
                        + (((M31_4.clone() * sha256_bit_col51.clone())
                            * sha256_bit_col62.clone())
                            * sha256_bit_col71.clone()))
                        * M31_512.clone()))
                    + (((((sha256_bit_col52.clone() + sha256_bit_col63.clone())
                        + sha256_bit_col40.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col52.clone()
                                * sha256_bit_col63.clone())
                                + (sha256_bit_col63.clone()
                                    * sha256_bit_col40.clone()))
                                + (sha256_bit_col40.clone()
                                    * sha256_bit_col52.clone()))))
                        + (((M31_4.clone() * sha256_bit_col52.clone())
                            * sha256_bit_col63.clone())
                            * sha256_bit_col40.clone()))
                        * M31_1024.clone()))
                    + (((((sha256_bit_col53.clone() + sha256_bit_col64.clone())
                        + sha256_bit_col41.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col53.clone()
                                * sha256_bit_col64.clone())
                                + (sha256_bit_col64.clone()
                                    * sha256_bit_col41.clone()))
                                + (sha256_bit_col41.clone()
                                    * sha256_bit_col53.clone()))))
                        + (((M31_4.clone() * sha256_bit_col53.clone())
                            * sha256_bit_col64.clone())
                            * sha256_bit_col41.clone()))
                        * M31_2048.clone()))
                    + (((((sha256_bit_col54.clone() + sha256_bit_col65.clone())
                        + sha256_bit_col42.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col54.clone() * sha256_bit_col65.clone())
                                + (sha256_bit_col65.clone()
                                    * sha256_bit_col42.clone()))
                                + (sha256_bit_col42.clone()
                                    * sha256_bit_col54.clone()))))
                        + (((M31_4.clone() * sha256_bit_col54.clone())
                            * sha256_bit_col65.clone())
                            * sha256_bit_col42.clone()))
                        * M31_4096.clone()))
                    + (((((sha256_bit_col55.clone() + sha256_bit_col66.clone())
                        + sha256_bit_col43.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col55.clone() * sha256_bit_col66.clone())
                                + (sha256_bit_col66.clone()
                                    * sha256_bit_col43.clone()))
                                + (sha256_bit_col43.clone() * sha256_bit_col55.clone()))))
                        + (((M31_4.clone() * sha256_bit_col55.clone())
                            * sha256_bit_col66.clone())
                            * sha256_bit_col43.clone()))
                        * M31_8192.clone()))
                    + (((((sha256_bit_col56.clone() + sha256_bit_col67.clone())
                        + sha256_bit_col44.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col56.clone() * sha256_bit_col67.clone())
                                + (sha256_bit_col67.clone() * sha256_bit_col44.clone()))
                                + (sha256_bit_col44.clone() * sha256_bit_col56.clone()))))
                        + (((M31_4.clone() * sha256_bit_col56.clone())
                            * sha256_bit_col67.clone())
                            * sha256_bit_col44.clone()))
                        * M31_16384.clone()))
                    + (((((sha256_bit_col57.clone() + sha256_bit_col68.clone())
                        + sha256_bit_col45.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col57.clone() * sha256_bit_col68.clone())
                                + (sha256_bit_col68.clone() * sha256_bit_col45.clone()))
                                + (sha256_bit_col45.clone() * sha256_bit_col57.clone()))))
                        + (((M31_4.clone() * sha256_bit_col57.clone())
                            * sha256_bit_col68.clone())
                            * sha256_bit_col45.clone()))
                        * M31_32768.clone())))
                + (((((((((((((((((((sha256_bit_col40.clone()
                    * sha256_bit_col72.clone())
                    + (sha256_bit_col72.clone() * sha256_bit_col104.clone()))
                    + (sha256_bit_col104.clone() * sha256_bit_col40.clone()))
                    - (((M31_2.clone() * sha256_bit_col40.clone())
                        * sha256_bit_col72.clone())
                        * sha256_bit_col104.clone()))
                    + (((((sha256_bit_col41.clone()
                        * sha256_bit_col73.clone())
                        + (sha256_bit_col73.clone()
                            * sha256_bit_col105.clone()))
                        + (sha256_bit_col105.clone()
                            * sha256_bit_col41.clone()))
                        - (((M31_2.clone() * sha256_bit_col41.clone())
                            * sha256_bit_col73.clone())
                            * sha256_bit_col105.clone()))
                        * M31_2.clone()))
                    + (((((sha256_bit_col42.clone()
                        * sha256_bit_col74.clone())
                        + (sha256_bit_col74.clone()
                            * sha256_bit_col106.clone()))
                        + (sha256_bit_col106.clone()
                            * sha256_bit_col42.clone()))
                        - (((M31_2.clone() * sha256_bit_col42.clone())
                            * sha256_bit_col74.clone())
                            * sha256_bit_col106.clone()))
                        * M31_4.clone()))
                    + (((((sha256_bit_col43.clone() * sha256_bit_col75.clone())
                        + (sha256_bit_col75.clone()
                            * sha256_bit_col107.clone()))
                        + (sha256_bit_col107.clone() * sha256_bit_col43.clone()))
                        - (((M31_2.clone() * sha256_bit_col43.clone())
                            * sha256_bit_col75.clone())
                            * sha256_bit_col107.clone()))
                        * M31_8.clone()))
                    + (((((sha256_bit_col44.clone() * sha256_bit_col76.clone())
                        + (sha256_bit_col76.clone() * sha256_bit_col108.clone()))
                        + (sha256_bit_col108.clone() * sha256_bit_col44.clone()))
                        - (((M31_2.clone() * sha256_bit_col44.clone())
                            * sha256_bit_col76.clone())
                            * sha256_bit_col108.clone()))
                        * M31_16.clone()))
                    + (((((sha256_bit_col45.clone() * sha256_bit_col77.clone())
                        + (sha256_bit_col77.clone() * sha256_bit_col109.clone()))
                        + (sha256_bit_col109.clone() * sha256_bit_col45.clone()))
                        - (((M31_2.clone() * sha256_bit_col45.clone())
                            * sha256_bit_col77.clone())
                            * sha256_bit_col109.clone()))
                        * M31_32.clone()))
                    + (((((sha256_bit_col46.clone() * sha256_bit_col78.clone())
                        + (sha256_bit_col78.clone() * sha256_bit_col110.clone()))
                        + (sha256_bit_col110.clone() * sha256_bit_col46.clone()))
                        - (((M31_2.clone() * sha256_bit_col46.clone())
                            * sha256_bit_col78.clone())
                            * sha256_bit_col110.clone()))
                        * M31_64.clone()))
                    + (((((sha256_bit_col47.clone() * sha256_bit_col79.clone())
                        + (sha256_bit_col79.clone() * sha256_bit_col111.clone()))
                        + (sha256_bit_col111.clone() * sha256_bit_col47.clone()))
                        - (((M31_2.clone() * sha256_bit_col47.clone())
                            * sha256_bit_col79.clone())
                            * sha256_bit_col111.clone()))
                        * M31_128.clone()))
                    + (((((sha256_bit_col48.clone() * sha256_bit_col80.clone())
                        + (sha256_bit_col80.clone() * sha256_bit_col112.clone()))
                        + (sha256_bit_col112.clone() * sha256_bit_col48.clone()))
                        - (((M31_2.clone() * sha256_bit_col48.clone())
                            * sha256_bit_col80.clone())
                            * sha256_bit_col112.clone()))
                        * M31_256.clone()))
                    + (((((sha256_bit_col49.clone() * sha256_bit_col81.clone())
                        + (sha256_bit_col81.clone() * sha256_bit_col113.clone()))
                        + (sha256_bit_col113.clone() * sha256_bit_col49.clone()))
                        - (((M31_2.clone() * sha256_bit_col49.clone())
                            * sha256_bit_col81.clone())
                            * sha256_bit_col113.clone()))
                        * M31_512.clone()))
                    + (((((sha256_bit_col50.clone() * sha256_bit_col82.clone())
                        + (sha256_bit_col82.clone() * sha256_bit_col114.clone()))
                        + (sha256_bit_col114.clone() * sha256_bit_col50.clone()))
                        - (((M31_2.clone() * sha256_bit_col50.clone())
                            * sha256_bit_col82.clone())
                            * sha256_bit_col114.clone()))
                        * M31_1024.clone()))
                    + (((((sha256_bit_col51.clone() * sha256_bit_col83.clone())
                        + (sha256_bit_col83.clone() * sha256_bit_col115.clone()))
                        + (sha256_bit_col115.clone() * sha256_bit_col51.clone()))
                        - (((M31_2.clone() * sha256_bit_col51.clone())
                            * sha256_bit_col83.clone())
                            * sha256_bit_col115.clone()))
                        * M31_2048.clone()))
                    + (((((sha256_bit_col52.clone() * sha256_bit_col84.clone())
                        + (sha256_bit_col84.clone() * sha256_bit_col116.clone()))
                        + (sha256_bit_col116.clone() * sha256_bit_col52.clone()))
                        - (((M31_2.clone() * sha256_bit_col52.clone())
                            * sha256_bit_col84.clone())
                            * sha256_bit_col116.clone()))
                        * M31_4096.clone()))
                    + (((((sha256_bit_col53.clone() * sha256_bit_col85.clone())
                        + (sha256_bit_col85.clone() * sha256_bit_col117.clone()))
                        + (sha256_bit_col117.clone() * sha256_bit_col53.clone()))
                        - (((M31_2.clone() * sha256_bit_col53.clone())
                            * sha256_bit_col85.clone())
                            * sha256_bit_col117.clone()))
                        * M31_8192.clone()))
                    + (((((sha256_bit_col54.clone() * sha256_bit_col86.clone())
                        + (sha256_bit_col86.clone() * sha256_bit_col118.clone()))
                        + (sha256_bit_col118.clone() * sha256_bit_col54.clone()))
                        - (((M31_2.clone() * sha256_bit_col54.clone())
                            * sha256_bit_col86.clone())
                            * sha256_bit_col118.clone()))
                        * M31_16384.clone()))
                    + (((((sha256_bit_col55.clone() * sha256_bit_col87.clone())
                        + (sha256_bit_col87.clone() * sha256_bit_col119.clone()))
                        + (sha256_bit_col119.clone() * sha256_bit_col55.clone()))
                        - (((M31_2.clone() * sha256_bit_col55.clone())
                            * sha256_bit_col87.clone())
                            * sha256_bit_col119.clone()))
                        * M31_32768.clone())))
                - (((((((((((((((sum_bit_col270.clone()
                    + (sum_bit_col271.clone() * M31_2.clone()))
                    + (sum_bit_col272.clone() * M31_4.clone()))
                    + (sum_bit_col273.clone() * M31_8.clone()))
                    + (sum_bit_col274.clone() * M31_16.clone()))
                    + (sum_bit_col275.clone() * M31_32.clone()))
                    + (sum_bit_col276.clone() * M31_64.clone()))
                    + (sum_bit_col277.clone() * M31_128.clone()))
                    + (sum_bit_col278.clone() * M31_256.clone()))
                    + (sum_bit_col279.clone() * M31_512.clone()))
                    + (sum_bit_col280.clone() * M31_1024.clone()))
                    + (sum_bit_col281.clone() * M31_2048.clone()))
                    + (sum_bit_col282.clone() * M31_4096.clone()))
                    + (sum_bit_col283.clone() * M31_8192.clone()))
                    + (sum_bit_col284.clone() * M31_16384.clone()))
                    + (sum_bit_col285.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_lo_bit_col286.clone()
                        + (carry_lo_bit_col287.clone() * M31_2.clone()))
                        + (carry_lo_bit_col288.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col289.clone() * (sum_bit_col289.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col290.clone() * (sum_bit_col290.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col291.clone() * (sum_bit_col291.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col292.clone() * (sum_bit_col292.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col293.clone() * (sum_bit_col293.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col294.clone() * (sum_bit_col294.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col295.clone() * (sum_bit_col295.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col296.clone() * (sum_bit_col296.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col297.clone() * (sum_bit_col297.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col298.clone() * (sum_bit_col298.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col299.clone() * (sum_bit_col299.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col300.clone() * (sum_bit_col300.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col301.clone() * (sum_bit_col301.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col302.clone() * (sum_bit_col302.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col303.clone() * (sum_bit_col303.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col304.clone() * (sum_bit_col304.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col305.clone() * (carry_hi_bit_col305.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col306.clone() * (carry_hi_bit_col306.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col307.clone() * (carry_hi_bit_col307.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            (((((((((input_state_in_7_limb_1_col15.clone()
                + (((((((((((((((((((sha256_bit_col158.clone()
                    + sha256_bit_col163.clone())
                    + sha256_bit_col145.clone())
                    - (M31_2.clone()
                        * (((sha256_bit_col158.clone()
                            * sha256_bit_col163.clone())
                            + (sha256_bit_col163.clone()
                                * sha256_bit_col145.clone()))
                            + (sha256_bit_col145.clone()
                                * sha256_bit_col158.clone()))))
                    + (((M31_4.clone() * sha256_bit_col158.clone())
                        * sha256_bit_col163.clone())
                        * sha256_bit_col145.clone()))
                    + (((((sha256_bit_col159.clone()
                        + sha256_bit_col164.clone())
                        + sha256_bit_col146.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col159.clone()
                                * sha256_bit_col164.clone())
                                + (sha256_bit_col164.clone()
                                    * sha256_bit_col146.clone()))
                                + (sha256_bit_col146.clone()
                                    * sha256_bit_col159.clone()))))
                        + (((M31_4.clone() * sha256_bit_col159.clone())
                            * sha256_bit_col164.clone())
                            * sha256_bit_col146.clone()))
                        * M31_2.clone()))
                    + (((((sha256_bit_col160.clone()
                        + sha256_bit_col165.clone())
                        + sha256_bit_col147.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col160.clone()
                                * sha256_bit_col165.clone())
                                + (sha256_bit_col165.clone()
                                    * sha256_bit_col147.clone()))
                                + (sha256_bit_col147.clone()
                                    * sha256_bit_col160.clone()))))
                        + (((M31_4.clone() * sha256_bit_col160.clone())
                            * sha256_bit_col165.clone())
                            * sha256_bit_col147.clone()))
                        * M31_4.clone()))
                    + (((((sha256_bit_col161.clone()
                        + sha256_bit_col166.clone())
                        + sha256_bit_col148.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col161.clone()
                                * sha256_bit_col166.clone())
                                + (sha256_bit_col166.clone()
                                    * sha256_bit_col148.clone()))
                                + (sha256_bit_col148.clone()
                                    * sha256_bit_col161.clone()))))
                        + (((M31_4.clone() * sha256_bit_col161.clone())
                            * sha256_bit_col166.clone())
                            * sha256_bit_col148.clone()))
                        * M31_8.clone()))
                    + (((((sha256_bit_col162.clone()
                        + sha256_bit_col167.clone())
                        + sha256_bit_col149.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col162.clone()
                                * sha256_bit_col167.clone())
                                + (sha256_bit_col167.clone()
                                    * sha256_bit_col149.clone()))
                                + (sha256_bit_col149.clone()
                                    * sha256_bit_col162.clone()))))
                        + (((M31_4.clone() * sha256_bit_col162.clone())
                            * sha256_bit_col167.clone())
                            * sha256_bit_col149.clone()))
                        * M31_16.clone()))
                    + (((((sha256_bit_col163.clone()
                        + sha256_bit_col136.clone())
                        + sha256_bit_col150.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col163.clone()
                                * sha256_bit_col136.clone())
                                + (sha256_bit_col136.clone()
                                    * sha256_bit_col150.clone()))
                                + (sha256_bit_col150.clone()
                                    * sha256_bit_col163.clone()))))
                        + (((M31_4.clone() * sha256_bit_col163.clone())
                            * sha256_bit_col136.clone())
                            * sha256_bit_col150.clone()))
                        * M31_32.clone()))
                    + (((((sha256_bit_col164.clone()
                        + sha256_bit_col137.clone())
                        + sha256_bit_col151.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col164.clone()
                                * sha256_bit_col137.clone())
                                + (sha256_bit_col137.clone()
                                    * sha256_bit_col151.clone()))
                                + (sha256_bit_col151.clone()
                                    * sha256_bit_col164.clone()))))
                        + (((M31_4.clone() * sha256_bit_col164.clone())
                            * sha256_bit_col137.clone())
                            * sha256_bit_col151.clone()))
                        * M31_64.clone()))
                    + (((((sha256_bit_col165.clone()
                        + sha256_bit_col138.clone())
                        + sha256_bit_col152.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col165.clone()
                                * sha256_bit_col138.clone())
                                + (sha256_bit_col138.clone()
                                    * sha256_bit_col152.clone()))
                                + (sha256_bit_col152.clone()
                                    * sha256_bit_col165.clone()))))
                        + (((M31_4.clone() * sha256_bit_col165.clone())
                            * sha256_bit_col138.clone())
                            * sha256_bit_col152.clone()))
                        * M31_128.clone()))
                    + (((((sha256_bit_col166.clone()
                        + sha256_bit_col139.clone())
                        + sha256_bit_col153.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col166.clone()
                                * sha256_bit_col139.clone())
                                + (sha256_bit_col139.clone()
                                    * sha256_bit_col153.clone()))
                                + (sha256_bit_col153.clone()
                                    * sha256_bit_col166.clone()))))
                        + (((M31_4.clone() * sha256_bit_col166.clone())
                            * sha256_bit_col139.clone())
                            * sha256_bit_col153.clone()))
                        * M31_256.clone()))
                    + (((((sha256_bit_col167.clone()
                        + sha256_bit_col140.clone())
                        + sha256_bit_col154.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col167.clone()
                                * sha256_bit_col140.clone())
                                + (sha256_bit_col140.clone()
                                    * sha256_bit_col154.clone()))
                                + (sha256_bit_col154.clone()
                                    * sha256_bit_col167.clone()))))
                        + (((M31_4.clone() * sha256_bit_col167.clone())
                            * sha256_bit_col140.clone())
                            * sha256_bit_col154.clone()))
                        * M31_512.clone()))
                    + (((((sha256_bit_col136.clone()
                        + sha256_bit_col141.clone())
                        + sha256_bit_col155.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col136.clone()
                                * sha256_bit_col141.clone())
                                + (sha256_bit_col141.clone()
                                    * sha256_bit_col155.clone()))
                                + (sha256_bit_col155.clone()
                                    * sha256_bit_col136.clone()))))
                        + (((M31_4.clone() * sha256_bit_col136.clone())
                            * sha256_bit_col141.clone())
                            * sha256_bit_col155.clone()))
                        * M31_1024.clone()))
                    + (((((sha256_bit_col137.clone() + sha256_bit_col142.clone())
                        + sha256_bit_col156.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col137.clone()
                                * sha256_bit_col142.clone())
                                + (sha256_bit_col142.clone()
                                    * sha256_bit_col156.clone()))
                                + (sha256_bit_col156.clone()
                                    * sha256_bit_col137.clone()))))
                        + (((M31_4.clone() * sha256_bit_col137.clone())
                            * sha256_bit_col142.clone())
                            * sha256_bit_col156.clone()))
                        * M31_2048.clone()))
                    + (((((sha256_bit_col138.clone() + sha256_bit_col143.clone())
                        + sha256_bit_col157.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col138.clone()
                                * sha256_bit_col143.clone())
                                + (sha256_bit_col143.clone()
                                    * sha256_bit_col157.clone()))
                                + (sha256_bit_col157.clone()
                                    * sha256_bit_col138.clone()))))
                        + (((M31_4.clone() * sha256_bit_col138.clone())
                            * sha256_bit_col143.clone())
                            * sha256_bit_col157.clone()))
                        * M31_4096.clone()))
                    + (((((sha256_bit_col139.clone() + sha256_bit_col144.clone())
                        + sha256_bit_col158.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col139.clone()
                                * sha256_bit_col144.clone())
                                + (sha256_bit_col144.clone()
                                    * sha256_bit_col158.clone()))
                                + (sha256_bit_col158.clone()
                                    * sha256_bit_col139.clone()))))
                        + (((M31_4.clone() * sha256_bit_col139.clone())
                            * sha256_bit_col144.clone())
                            * sha256_bit_col158.clone()))
                        * M31_8192.clone()))
                    + (((((sha256_bit_col140.clone() + sha256_bit_col145.clone())
                        + sha256_bit_col159.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col140.clone()
                                * sha256_bit_col145.clone())
                                + (sha256_bit_col145.clone()
                                    * sha256_bit_col159.clone()))
                                + (sha256_bit_col159.clone()
                                    * sha256_bit_col140.clone()))))
                        + (((M31_4.clone() * sha256_bit_col140.clone())
                            * sha256_bit_col145.clone())
                            * sha256_bit_col159.clone()))
                        * M31_16384.clone()))
                    + (((((sha256_bit_col141.clone() + sha256_bit_col146.clone())
                        + sha256_bit_col160.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col141.clone()
                                * sha256_bit_col146.clone())
                                + (sha256_bit_col146.clone()
                                    * sha256_bit_col160.clone()))
                                + (sha256_bit_col160.clone()
                                    * sha256_bit_col141.clone()))))
                        + (((M31_4.clone() * sha256_bit_col141.clone())
                            * sha256_bit_col146.clone())
                            * sha256_bit_col160.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col216.clone()
                    + (sha256_bit_col152.clone()
                        * (sha256_bit_col184.clone()
                            - sha256_bit_col216.clone())))
                    + ((sha256_bit_col217.clone()
                        + (sha256_bit_col153.clone()
                            * (sha256_bit_col185.clone()
                                - sha256_bit_col217.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col218.clone()
                        + (sha256_bit_col154.clone()
                            * (sha256_bit_col186.clone()
                                - sha256_bit_col218.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col219.clone()
                        + (sha256_bit_col155.clone()
                            * (sha256_bit_col187.clone()
                                - sha256_bit_col219.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col220.clone()
                        + (sha256_bit_col156.clone()
                            * (sha256_bit_col188.clone()
                                - sha256_bit_col220.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col221.clone()
                        + (sha256_bit_col157.clone()
                            * (sha256_bit_col189.clone()
                                - sha256_bit_col221.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col222.clone()
                        + (sha256_bit_col158.clone()
                            * (sha256_bit_col190.clone()
                                - sha256_bit_col222.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col223.clone()
                        + (sha256_bit_col159.clone()
                            * (sha256_bit_col191.clone()
                                - sha256_bit_col223.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col224.clone()
                        + (sha256_bit_col160.clone()
                            * (sha256_bit_col192.clone()
                                - sha256_bit_col224.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col225.clone()
                        + (sha256_bit_col161.clone()
                            * (sha256_bit_col193.clone()
                                - sha256_bit_col225.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col226.clone()
                        + (sha256_bit_col162.clone()
                            * (sha256_bit_col194.clone()
                                - sha256_bit_col226.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col227.clone()
                        + (sha256_bit_col163.clone()
                            * (sha256_bit_col195.clone()
                                - sha256_bit_col227.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col228.clone()
                        + (sha256_bit_col164.clone()
                            * (sha256_bit_col196.clone()
                                - sha256_bit_col228.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col229.clone()
                        + (sha256_bit_col165.clone()
                            * (sha256_bit_col197.clone() - sha256_bit_col229.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col230.clone()
                        + (sha256_bit_col166.clone()
                            * (sha256_bit_col198.clone() - sha256_bit_col230.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col231.clone()
                        + (sha256_bit_col167.clone()
                            * (sha256_bit_col199.clone() - sha256_bit_col231.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_hi_0.clone())
                + input_w_0_limb_1_col17.clone())
                + (((((((((((((((((((sha256_bit_col58.clone()
                    + sha256_bit_col69.clone())
                    + sha256_bit_col46.clone())
                    - (M31_2.clone()
                        * (((sha256_bit_col58.clone()
                            * sha256_bit_col69.clone())
                            + (sha256_bit_col69.clone()
                                * sha256_bit_col46.clone()))
                            + (sha256_bit_col46.clone()
                                * sha256_bit_col58.clone()))))
                    + (((M31_4.clone() * sha256_bit_col58.clone())
                        * sha256_bit_col69.clone())
                        * sha256_bit_col46.clone()))
                    + (((((sha256_bit_col59.clone()
                        + sha256_bit_col70.clone())
                        + sha256_bit_col47.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col59.clone()
                                * sha256_bit_col70.clone())
                                + (sha256_bit_col70.clone()
                                    * sha256_bit_col47.clone()))
                                + (sha256_bit_col47.clone()
                                    * sha256_bit_col59.clone()))))
                        + (((M31_4.clone() * sha256_bit_col59.clone())
                            * sha256_bit_col70.clone())
                            * sha256_bit_col47.clone()))
                        * M31_2.clone()))
                    + (((((sha256_bit_col60.clone()
                        + sha256_bit_col71.clone())
                        + sha256_bit_col48.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col60.clone()
                                * sha256_bit_col71.clone())
                                + (sha256_bit_col71.clone()
                                    * sha256_bit_col48.clone()))
                                + (sha256_bit_col48.clone()
                                    * sha256_bit_col60.clone()))))
                        + (((M31_4.clone() * sha256_bit_col60.clone())
                            * sha256_bit_col71.clone())
                            * sha256_bit_col48.clone()))
                        * M31_4.clone()))
                    + (((((sha256_bit_col61.clone()
                        + sha256_bit_col40.clone())
                        + sha256_bit_col49.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col61.clone()
                                * sha256_bit_col40.clone())
                                + (sha256_bit_col40.clone()
                                    * sha256_bit_col49.clone()))
                                + (sha256_bit_col49.clone()
                                    * sha256_bit_col61.clone()))))
                        + (((M31_4.clone() * sha256_bit_col61.clone())
                            * sha256_bit_col40.clone())
                            * sha256_bit_col49.clone()))
                        * M31_8.clone()))
                    + (((((sha256_bit_col62.clone()
                        + sha256_bit_col41.clone())
                        + sha256_bit_col50.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col62.clone()
                                * sha256_bit_col41.clone())
                                + (sha256_bit_col41.clone()
                                    * sha256_bit_col50.clone()))
                                + (sha256_bit_col50.clone()
                                    * sha256_bit_col62.clone()))))
                        + (((M31_4.clone() * sha256_bit_col62.clone())
                            * sha256_bit_col41.clone())
                            * sha256_bit_col50.clone()))
                        * M31_16.clone()))
                    + (((((sha256_bit_col63.clone() + sha256_bit_col42.clone())
                        + sha256_bit_col51.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col63.clone()
                                * sha256_bit_col42.clone())
                                + (sha256_bit_col42.clone()
                                    * sha256_bit_col51.clone()))
                                + (sha256_bit_col51.clone()
                                    * sha256_bit_col63.clone()))))
                        + (((M31_4.clone() * sha256_bit_col63.clone())
                            * sha256_bit_col42.clone())
                            * sha256_bit_col51.clone()))
                        * M31_32.clone()))
                    + (((((sha256_bit_col64.clone() + sha256_bit_col43.clone())
                        + sha256_bit_col52.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col64.clone()
                                * sha256_bit_col43.clone())
                                + (sha256_bit_col43.clone()
                                    * sha256_bit_col52.clone()))
                                + (sha256_bit_col52.clone()
                                    * sha256_bit_col64.clone()))))
                        + (((M31_4.clone() * sha256_bit_col64.clone())
                            * sha256_bit_col43.clone())
                            * sha256_bit_col52.clone()))
                        * M31_64.clone()))
                    + (((((sha256_bit_col65.clone() + sha256_bit_col44.clone())
                        + sha256_bit_col53.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col65.clone()
                                * sha256_bit_col44.clone())
                                + (sha256_bit_col44.clone()
                                    * sha256_bit_col53.clone()))
                                + (sha256_bit_col53.clone()
                                    * sha256_bit_col65.clone()))))
                        + (((M31_4.clone() * sha256_bit_col65.clone())
                            * sha256_bit_col44.clone())
                            * sha256_bit_col53.clone()))
                        * M31_128.clone()))
                    + (((((sha256_bit_col66.clone() + sha256_bit_col45.clone())
                        + sha256_bit_col54.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col66.clone()
                                * sha256_bit_col45.clone())
                                + (sha256_bit_col45.clone()
                                    * sha256_bit_col54.clone()))
                                + (sha256_bit_col54.clone()
                                    * sha256_bit_col66.clone()))))
                        + (((M31_4.clone() * sha256_bit_col66.clone())
                            * sha256_bit_col45.clone())
                            * sha256_bit_col54.clone()))
                        * M31_256.clone()))
                    + (((((sha256_bit_col67.clone() + sha256_bit_col46.clone())
                        + sha256_bit_col55.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col67.clone()
                                * sha256_bit_col46.clone())
                                + (sha256_bit_col46.clone()
                                    * sha256_bit_col55.clone()))
                                + (sha256_bit_col55.clone()
                                    * sha256_bit_col67.clone()))))
                        + (((M31_4.clone() * sha256_bit_col67.clone())
                            * sha256_bit_col46.clone())
                            * sha256_bit_col55.clone()))
                        * M31_512.clone()))
                    + (((((sha256_bit_col68.clone() + sha256_bit_col47.clone())
                        + sha256_bit_col56.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col68.clone()
                                * sha256_bit_col47.clone())
                                + (sha256_bit_col47.clone()
                                    * sha256_bit_col56.clone()))
                                + (sha256_bit_col56.clone()
                                    * sha256_bit_col68.clone()))))
                        + (((M31_4.clone() * sha256_bit_col68.clone())
                            * sha256_bit_col47.clone())
                            * sha256_bit_col56.clone()))
                        * M31_1024.clone()))
                    + (((((sha256_bit_col69.clone() + sha256_bit_col48.clone())
                        + sha256_bit_col57.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col69.clone()
                                * sha256_bit_col48.clone())
                                + (sha256_bit_col48.clone()
                                    * sha256_bit_col57.clone()))
                                + (sha256_bit_col57.clone()
                                    * sha256_bit_col69.clone()))))
                        + (((M31_4.clone() * sha256_bit_col69.clone())
                            * sha256_bit_col48.clone())
                            * sha256_bit_col57.clone()))
                        * M31_2048.clone()))
                    + (((((sha256_bit_col70.clone() + sha256_bit_col49.clone())
                        + sha256_bit_col58.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col70.clone()
                                * sha256_bit_col49.clone())
                                + (sha256_bit_col49.clone()
                                    * sha256_bit_col58.clone()))
                                + (sha256_bit_col58.clone()
                                    * sha256_bit_col70.clone()))))
                        + (((M31_4.clone() * sha256_bit_col70.clone())
                            * sha256_bit_col49.clone())
                            * sha256_bit_col58.clone()))
                        * M31_4096.clone()))
                    + (((((sha256_bit_col71.clone() + sha256_bit_col50.clone())
                        + sha256_bit_col59.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col71.clone() * sha256_bit_col50.clone())
                                + (sha256_bit_col50.clone()
                                    * sha256_bit_col59.clone()))
                                + (sha256_bit_col59.clone()
                                    * sha256_bit_col71.clone()))))
                        + (((M31_4.clone() * sha256_bit_col71.clone())
                            * sha256_bit_col50.clone())
                            * sha256_bit_col59.clone()))
                        * M31_8192.clone()))
                    + (((((sha256_bit_col40.clone() + sha256_bit_col51.clone())
                        + sha256_bit_col60.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col40.clone() * sha256_bit_col51.clone())
                                + (sha256_bit_col51.clone()
                                    * sha256_bit_col60.clone()))
                                + (sha256_bit_col60.clone() * sha256_bit_col40.clone()))))
                        + (((M31_4.clone() * sha256_bit_col40.clone())
                            * sha256_bit_col51.clone())
                            * sha256_bit_col60.clone()))
                        * M31_16384.clone()))
                    + (((((sha256_bit_col41.clone() + sha256_bit_col52.clone())
                        + sha256_bit_col61.clone())
                        - (M31_2.clone()
                            * (((sha256_bit_col41.clone() * sha256_bit_col52.clone())
                                + (sha256_bit_col52.clone() * sha256_bit_col61.clone()))
                                + (sha256_bit_col61.clone() * sha256_bit_col41.clone()))))
                        + (((M31_4.clone() * sha256_bit_col41.clone())
                            * sha256_bit_col52.clone())
                            * sha256_bit_col61.clone()))
                        * M31_32768.clone())))
                + (((((((((((((((((((sha256_bit_col56.clone()
                    * sha256_bit_col88.clone())
                    + (sha256_bit_col88.clone() * sha256_bit_col120.clone()))
                    + (sha256_bit_col120.clone() * sha256_bit_col56.clone()))
                    - (((M31_2.clone() * sha256_bit_col56.clone())
                        * sha256_bit_col88.clone())
                        * sha256_bit_col120.clone()))
                    + (((((sha256_bit_col57.clone()
                        * sha256_bit_col89.clone())
                        + (sha256_bit_col89.clone()
                            * sha256_bit_col121.clone()))
                        + (sha256_bit_col121.clone()
                            * sha256_bit_col57.clone()))
                        - (((M31_2.clone() * sha256_bit_col57.clone())
                            * sha256_bit_col89.clone())
                            * sha256_bit_col121.clone()))
                        * M31_2.clone()))
                    + (((((sha256_bit_col58.clone()
                        * sha256_bit_col90.clone())
                        + (sha256_bit_col90.clone()
                            * sha256_bit_col122.clone()))
                        + (sha256_bit_col122.clone()
                            * sha256_bit_col58.clone()))
                        - (((M31_2.clone() * sha256_bit_col58.clone())
                            * sha256_bit_col90.clone())
                            * sha256_bit_col122.clone()))
                        * M31_4.clone()))
                    + (((((sha256_bit_col59.clone()
                        * sha256_bit_col91.clone())
                        + (sha256_bit_col91.clone()
                            * sha256_bit_col123.clone()))
                        + (sha256_bit_col123.clone()
                            * sha256_bit_col59.clone()))
                        - (((M31_2.clone() * sha256_bit_col59.clone())
                            * sha256_bit_col91.clone())
                            * sha256_bit_col123.clone()))
                        * M31_8.clone()))
                    + (((((sha256_bit_col60.clone() * sha256_bit_col92.clone())
                        + (sha256_bit_col92.clone()
                            * sha256_bit_col124.clone()))
                        + (sha256_bit_col124.clone() * sha256_bit_col60.clone()))
                        - (((M31_2.clone() * sha256_bit_col60.clone())
                            * sha256_bit_col92.clone())
                            * sha256_bit_col124.clone()))
                        * M31_16.clone()))
                    + (((((sha256_bit_col61.clone() * sha256_bit_col93.clone())
                        + (sha256_bit_col93.clone() * sha256_bit_col125.clone()))
                        + (sha256_bit_col125.clone() * sha256_bit_col61.clone()))
                        - (((M31_2.clone() * sha256_bit_col61.clone())
                            * sha256_bit_col93.clone())
                            * sha256_bit_col125.clone()))
                        * M31_32.clone()))
                    + (((((sha256_bit_col62.clone() * sha256_bit_col94.clone())
                        + (sha256_bit_col94.clone() * sha256_bit_col126.clone()))
                        + (sha256_bit_col126.clone() * sha256_bit_col62.clone()))
                        - (((M31_2.clone() * sha256_bit_col62.clone())
                            * sha256_bit_col94.clone())
                            * sha256_bit_col126.clone()))
                        * M31_64.clone()))
                    + (((((sha256_bit_col63.clone() * sha256_bit_col95.clone())
                        + (sha256_bit_col95.clone() * sha256_bit_col127.clone()))
                        + (sha256_bit_col127.clone() * sha256_bit_col63.clone()))
                        - (((M31_2.clone() * sha256_bit_col63.clone())
                            * sha256_bit_col95.clone())
                            * sha256_bit_col127.clone()))
                        * M31_128.clone()))
                    + (((((sha256_bit_col64.clone() * sha256_bit_col96.clone())
                        + (sha256_bit_col96.clone() * sha256_bit_col128.clone()))
                        + (sha256_bit_col128.clone() * sha256_bit_col64.clone()))
                        - (((M31_2.clone() * sha256_bit_col64.clone())
                            * sha256_bit_col96.clone())
                            * sha256_bit_col128.clone()))
                        * M31_256.clone()))
                    + (((((sha256_bit_col65.clone() * sha256_bit_col97.clone())
                        + (sha256_bit_col97.clone() * sha256_bit_col129.clone()))
                        + (sha256_bit_col129.clone() * sha256_bit_col65.clone()))
                        - (((M31_2.clone() * sha256_bit_col65.clone())
                            * sha256_bit_col97.clone())
                            * sha256_bit_col129.clone()))
                        * M31_512.clone()))
                    + (((((sha256_bit_col66.clone() * sha256_bit_col98.clone())
                        + (sha256_bit_col98.clone() * sha256_bit_col130.clone()))
                        + (sha256_bit_col130.clone() * sha256_bit_col66.clone()))
                        - (((M31_2.clone() * sha256_bit_col66.clone())
                            * sha256_bit_col98.clone())
                            * sha256_bit_col130.clone()))
                        * M31_1024.clone()))
                    + (((((sha256_bit_col67.clone() * sha256_bit_col99.clone())
                        + (sha256_bit_col99.clone() * sha256_bit_col131.clone()))
                        + (sha256_bit_col131.clone() * sha256_bit_col67.clone()))
                        - (((M31_2.clone() * sha256_bit_col67.clone())
                            * sha256_bit_col99.clone())
                            * sha256_bit_col131.clone()))
                        * M31_2048.clone()))
                    + (((((sha256_bit_col68.clone() * sha256_bit_col100.clone())
                        + (sha256_bit_col100.clone() * sha256_bit_col132.clone()))
                        + (sha256_bit_col132.clone() * sha256_bit_col68.clone()))
                        - (((M31_2.clone() * sha256_bit_col68.clone())
                            * sha256_bit_col100.clone())
                            * sha256_bit_col132.clone()))
                        * M31_4096.clone()))
                    + (((((sha256_bit_col69.clone() * sha256_bit_col101.clone())
                        + (sha256_bit_col101.clone() * sha256_bit_col133.clone()))
                        + (sha256_bit_col133.clone() * sha256_bit_col69.clone()))
                        - (((M31_2.clone() * sha256_bit_col69.clone())
                            * sha256_bit_col101.clone())
                            * sha256_bit_col133.clone()))
                        * M31_8192.clone()))
                    + (((((sha256_bit_col70.clone() * sha256_bit_col102.clone())
                        + (sha256_bit_col102.clone() * sha256_bit_col134.clone()))
                        + (sha256_bit_col134.clone() * sha256_bit_col70.clone()))
                        - (((M31_2.clone() * sha256_bit_col70.clone())
                            * sha256_bit_col102.clone())
                            * sha256_bit_col134.clone()))
                        * M31_16384.clone()))
                    + (((((sha256_bit_col71.clone() * sha256_bit_col103.clone())
                        + (sha256_bit_col103.clone() * sha256_bit_col135.clone()))
                        + (sha256_bit_col135.clone() * sha256_bit_col71.clone()))
                        - (((M31_2.clone() * sha256_bit_col71.clone())
                            * sha256_bit_col103.clone())
                            * sha256_bit_col135.clone()))
                        * M31_32768.clone())))
                + ((carry_lo_bit_col286.clone()
                    + (carry_lo_bit_col287.clone() * M31_2.clone()))
                    + (carry_lo_bit_col288.clone() * M31_4.clone())))
                - (((((((((((((((sum_bit_col289.clone()
                    + (sum_bit_col290.clone() * M31_2.clone()))
                    + (sum_bit_col291.clone() * M31_4.clone()))
                    + (sum_bit_col292.clone() * M31_8.clone()))
                    + (sum_bit_col293.clone() * M31_16.clone()))
                    + (sum_bit_col294.clone() * M31_32.clone()))
                    + (sum_bit_col295.clone() * M31_64.clone()))
                    + (sum_bit_col296.clone() * M31_128.clone()))
                    + (sum_bit_col297.clone() * M31_256.clone()))
                    + (sum_bit_col298.clone() * M31_512.clone()))
                    + (sum_bit_col299.clone() * M31_1024.clone()))
                    + (sum_bit_col300.clone() * M31_2048.clone()))
                    + (sum_bit_col301.clone() * M31_4096.clone()))
                    + (sum_bit_col302.clone() * M31_8192.clone()))
                    + (sum_bit_col303.clone() * M31_16384.clone()))
                    + (sum_bit_col304.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_hi_bit_col305.clone()
                        + (carry_hi_bit_col306.clone() * M31_2.clone()))
                        + (carry_hi_bit_col307.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col308.clone() * (sum_bit_col308.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col309.clone() * (sum_bit_col309.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col310.clone() * (sum_bit_col310.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col311.clone() * (sum_bit_col311.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col312.clone() * (sum_bit_col312.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col313.clone() * (sum_bit_col313.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col314.clone() * (sum_bit_col314.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col315.clone() * (sum_bit_col315.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col316.clone() * (sum_bit_col316.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col317.clone() * (sum_bit_col317.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col318.clone() * (sum_bit_col318.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col319.clone() * (sum_bit_col319.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col320.clone() * (sum_bit_col320.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col321.clone() * (sum_bit_col321.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col322.clone() * (sum_bit_col322.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col323.clone() * (sum_bit_col323.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col324.clone() * (carry_lo_bit_col324.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col325.clone() * (carry_lo_bit_col325.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col326.clone() * (carry_lo_bit_col326.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            ((((((((((((((((((((((sha256_bit_col104.clone()
                + (sha256_bit_col105.clone() * M31_2.clone()))
                + (sha256_bit_col106.clone() * M31_4.clone()))
                + (sha256_bit_col107.clone() * M31_8.clone()))
                + (sha256_bit_col108.clone() * M31_16.clone()))
                + (sha256_bit_col109.clone() * M31_32.clone()))
                + (sha256_bit_col110.clone() * M31_64.clone()))
                + (sha256_bit_col111.clone() * M31_128.clone()))
                + (sha256_bit_col112.clone() * M31_256.clone()))
                + (sha256_bit_col113.clone() * M31_512.clone()))
                + (sha256_bit_col114.clone() * M31_1024.clone()))
                + (sha256_bit_col115.clone() * M31_2048.clone()))
                + (sha256_bit_col116.clone() * M31_4096.clone()))
                + (sha256_bit_col117.clone() * M31_8192.clone()))
                + (sha256_bit_col118.clone() * M31_16384.clone()))
                + (sha256_bit_col119.clone() * M31_32768.clone()))
                + (((((((((((((((sha256_bit_col200.clone()
                    + (sha256_bit_col201.clone() * M31_2.clone()))
                    + (sha256_bit_col202.clone() * M31_4.clone()))
                    + (sha256_bit_col203.clone() * M31_8.clone()))
                    + (sha256_bit_col204.clone() * M31_16.clone()))
                    + (sha256_bit_col205.clone() * M31_32.clone()))
                    + (sha256_bit_col206.clone() * M31_64.clone()))
                    + (sha256_bit_col207.clone() * M31_128.clone()))
                    + (sha256_bit_col208.clone() * M31_256.clone()))
                    + (sha256_bit_col209.clone() * M31_512.clone()))
                    + (sha256_bit_col210.clone() * M31_1024.clone()))
                    + (sha256_bit_col211.clone() * M31_2048.clone()))
                    + (sha256_bit_col212.clone() * M31_4096.clone()))
                    + (sha256_bit_col213.clone() * M31_8192.clone()))
                    + (sha256_bit_col214.clone() * M31_16384.clone()))
                    + (sha256_bit_col215.clone() * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col238.clone()
                    + sum_bit_col243.clone())
                    + sum_bit_col260.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col238.clone()
                            * sum_bit_col243.clone())
                            + (sum_bit_col243.clone()
                                * sum_bit_col260.clone()))
                            + (sum_bit_col260.clone()
                                * sum_bit_col238.clone()))))
                    + (((M31_4.clone() * sum_bit_col238.clone())
                        * sum_bit_col243.clone())
                        * sum_bit_col260.clone()))
                    + (((((sum_bit_col239.clone()
                        + sum_bit_col244.clone())
                        + sum_bit_col261.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col239.clone()
                                * sum_bit_col244.clone())
                                + (sum_bit_col244.clone()
                                    * sum_bit_col261.clone()))
                                + (sum_bit_col261.clone()
                                    * sum_bit_col239.clone()))))
                        + (((M31_4.clone() * sum_bit_col239.clone())
                            * sum_bit_col244.clone())
                            * sum_bit_col261.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col240.clone() + sum_bit_col245.clone())
                        + sum_bit_col262.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col240.clone()
                                * sum_bit_col245.clone())
                                + (sum_bit_col245.clone()
                                    * sum_bit_col262.clone()))
                                + (sum_bit_col262.clone()
                                    * sum_bit_col240.clone()))))
                        + (((M31_4.clone() * sum_bit_col240.clone())
                            * sum_bit_col245.clone())
                            * sum_bit_col262.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col241.clone() + sum_bit_col246.clone())
                        + sum_bit_col263.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col241.clone()
                                * sum_bit_col246.clone())
                                + (sum_bit_col246.clone()
                                    * sum_bit_col263.clone()))
                                + (sum_bit_col263.clone()
                                    * sum_bit_col241.clone()))))
                        + (((M31_4.clone() * sum_bit_col241.clone())
                            * sum_bit_col246.clone())
                            * sum_bit_col263.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col242.clone() + sum_bit_col247.clone())
                        + sum_bit_col264.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col242.clone()
                                * sum_bit_col247.clone())
                                + (sum_bit_col247.clone()
                                    * sum_bit_col264.clone()))
                                + (sum_bit_col264.clone()
                                    * sum_bit_col242.clone()))))
                        + (((M31_4.clone() * sum_bit_col242.clone())
                            * sum_bit_col247.clone())
                            * sum_bit_col264.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col243.clone() + sum_bit_col251.clone())
                        + sum_bit_col265.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col243.clone()
                                * sum_bit_col251.clone())
                                + (sum_bit_col251.clone()
                                    * sum_bit_col265.clone()))
                                + (sum_bit_col265.clone()
                                    * sum_bit_col243.clone()))))
                        + (((M31_4.clone() * sum_bit_col243.clone())
                            * sum_bit_col251.clone())
                            * sum_bit_col265.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col244.clone() + sum_bit_col252.clone())
                        + sum_bit_col266.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col244.clone()
                                * sum_bit_col252.clone())
                                + (sum_bit_col252.clone()
                                    * sum_bit_col266.clone()))
                                + (sum_bit_col266.clone()
                                    * sum_bit_col244.clone()))))
                        + (((M31_4.clone() * sum_bit_col244.clone())
                            * sum_bit_col252.clone())
                            * sum_bit_col266.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col245.clone() + sum_bit_col253.clone())
                        + sum_bit_col232.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col245.clone()
                                * sum_bit_col253.clone())
                                + (sum_bit_col253.clone()
                                    * sum_bit_col232.clone()))
                                + (sum_bit_col232.clone()
                                    * sum_bit_col245.clone()))))
                        + (((M31_4.clone() * sum_bit_col245.clone())
                            * sum_bit_col253.clone())
                            * sum_bit_col232.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col246.clone() + sum_bit_col254.clone())
                        + sum_bit_col233.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col246.clone()
                                * sum_bit_col254.clone())
                                + (sum_bit_col254.clone()
                                    * sum_bit_col233.clone()))
                                + (sum_bit_col233.clone()
                                    * sum_bit_col246.clone()))))
                        + (((M31_4.clone() * sum_bit_col246.clone())
                            * sum_bit_col254.clone())
                            * sum_bit_col233.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col247.clone() + sum_bit_col255.clone())
                        + sum_bit_col234.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col247.clone()
                                * sum_bit_col255.clone())
                                + (sum_bit_col255.clone()
                                    * sum_bit_col234.clone()))
                                + (sum_bit_col234.clone()
                                    * sum_bit_col247.clone()))))
                        + (((M31_4.clone() * sum_bit_col247.clone())
                            * sum_bit_col255.clone())
                            * sum_bit_col234.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col251.clone() + sum_bit_col256.clone())
                        + sum_bit_col235.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col251.clone() * sum_bit_col256.clone())
                                + (sum_bit_col256.clone()
                                    * sum_bit_col235.clone()))
                                + (sum_bit_col235.clone()
                                    * sum_bit_col251.clone()))))
                        + (((M31_4.clone() * sum_bit_col251.clone())
                            * sum_bit_col256.clone())
                            * sum_bit_col235.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col252.clone() + sum_bit_col257.clone())
                        + sum_bit_col236.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col252.clone() * sum_bit_col257.clone())
                                + (sum_bit_col257.clone()
                                    * sum_bit_col236.clone()))
                                + (sum_bit_col236.clone() * sum_bit_col252.clone()))))
                        + (((M31_4.clone() * sum_bit_col252.clone())
                            * sum_bit_col257.clone())
                            * sum_bit_col236.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col253.clone() + sum_bit_col258.clone())
                        + sum_bit_col237.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col253.clone() * sum_bit_col258.clone())
                                + (sum_bit_col258.clone() * sum_bit_col237.clone()))
                                + (sum_bit_col237.clone() * sum_bit_col253.clone()))))
                        + (((M31_4.clone() * sum_bit_col253.clone())
                            * sum_bit_col258.clone())
                            * sum_bit_col237.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col254.clone() + sum_bit_col259.clone())
                        + sum_bit_col238.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col254.clone() * sum_bit_col259.clone())
                                + (sum_bit_col259.clone() * sum_bit_col238.clone()))
                                + (sum_bit_col238.clone() * sum_bit_col254.clone()))))
                        + (((M31_4.clone() * sum_bit_col254.clone())
                            * sum_bit_col259.clone())
                            * sum_bit_col238.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col255.clone() + sum_bit_col260.clone())
                        + sum_bit_col239.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col255.clone() * sum_bit_col260.clone())
                                + (sum_bit_col260.clone() * sum_bit_col239.clone()))
                                + (sum_bit_col239.clone() * sum_bit_col255.clone()))))
                        + (((M31_4.clone() * sum_bit_col255.clone())
                            * sum_bit_col260.clone())
                            * sum_bit_col239.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col256.clone() + sum_bit_col261.clone())
                        + sum_bit_col240.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col256.clone() * sum_bit_col261.clone())
                                + (sum_bit_col261.clone() * sum_bit_col240.clone()))
                                + (sum_bit_col240.clone() * sum_bit_col256.clone()))))
                        + (((M31_4.clone() * sum_bit_col256.clone())
                            * sum_bit_col261.clone())
                            * sum_bit_col240.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col168.clone()
                    + (sum_bit_col232.clone()
                        * (sha256_bit_col136.clone()
                            - sha256_bit_col168.clone())))
                    + ((sha256_bit_col169.clone()
                        + (sum_bit_col233.clone()
                            * (sha256_bit_col137.clone()
                                - sha256_bit_col169.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col170.clone()
                        + (sum_bit_col234.clone()
                            * (sha256_bit_col138.clone()
                                - sha256_bit_col170.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col171.clone()
                        + (sum_bit_col235.clone()
                            * (sha256_bit_col139.clone()
                                - sha256_bit_col171.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col172.clone()
                        + (sum_bit_col236.clone()
                            * (sha256_bit_col140.clone()
                                - sha256_bit_col172.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col173.clone()
                        + (sum_bit_col237.clone()
                            * (sha256_bit_col141.clone()
                                - sha256_bit_col173.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col174.clone()
                        + (sum_bit_col238.clone()
                            * (sha256_bit_col142.clone()
                                - sha256_bit_col174.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col175.clone()
                        + (sum_bit_col239.clone()
                            * (sha256_bit_col143.clone()
                                - sha256_bit_col175.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col176.clone()
                        + (sum_bit_col240.clone()
                            * (sha256_bit_col144.clone()
                                - sha256_bit_col176.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col177.clone()
                        + (sum_bit_col241.clone()
                            * (sha256_bit_col145.clone()
                                - sha256_bit_col177.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col178.clone()
                        + (sum_bit_col242.clone()
                            * (sha256_bit_col146.clone() - sha256_bit_col178.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col179.clone()
                        + (sum_bit_col243.clone()
                            * (sha256_bit_col147.clone() - sha256_bit_col179.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col180.clone()
                        + (sum_bit_col244.clone()
                            * (sha256_bit_col148.clone() - sha256_bit_col180.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col181.clone()
                        + (sum_bit_col245.clone()
                            * (sha256_bit_col149.clone() - sha256_bit_col181.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col182.clone()
                        + (sum_bit_col246.clone()
                            * (sha256_bit_col150.clone() - sha256_bit_col182.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col183.clone()
                        + (sum_bit_col247.clone()
                            * (sha256_bit_col151.clone() - sha256_bit_col183.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_lo_1.clone())
                + input_w_1_limb_0_col18.clone())
                - (((((((((((((((sum_bit_col308.clone()
                    + (sum_bit_col309.clone() * M31_2.clone()))
                    + (sum_bit_col310.clone() * M31_4.clone()))
                    + (sum_bit_col311.clone() * M31_8.clone()))
                    + (sum_bit_col312.clone() * M31_16.clone()))
                    + (sum_bit_col313.clone() * M31_32.clone()))
                    + (sum_bit_col314.clone() * M31_64.clone()))
                    + (sum_bit_col315.clone() * M31_128.clone()))
                    + (sum_bit_col316.clone() * M31_256.clone()))
                    + (sum_bit_col317.clone() * M31_512.clone()))
                    + (sum_bit_col318.clone() * M31_1024.clone()))
                    + (sum_bit_col319.clone() * M31_2048.clone()))
                    + (sum_bit_col320.clone() * M31_4096.clone()))
                    + (sum_bit_col321.clone() * M31_8192.clone()))
                    + (sum_bit_col322.clone() * M31_16384.clone()))
                    + (sum_bit_col323.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_lo_bit_col324.clone()
                        + (carry_lo_bit_col325.clone() * M31_2.clone()))
                        + (carry_lo_bit_col326.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col327.clone() * (sum_bit_col327.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col328.clone() * (sum_bit_col328.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col329.clone() * (sum_bit_col329.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col330.clone() * (sum_bit_col330.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col331.clone() * (sum_bit_col331.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col332.clone() * (sum_bit_col332.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col333.clone() * (sum_bit_col333.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col334.clone() * (sum_bit_col334.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col335.clone() * (sum_bit_col335.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col336.clone() * (sum_bit_col336.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col337.clone() * (sum_bit_col337.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col338.clone() * (sum_bit_col338.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col339.clone() * (sum_bit_col339.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col340.clone() * (sum_bit_col340.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col341.clone() * (sum_bit_col341.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col342.clone() * (sum_bit_col342.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col343.clone() * (carry_hi_bit_col343.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col344.clone() * (carry_hi_bit_col344.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col345.clone() * (carry_hi_bit_col345.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            (((((((((((((((((((((((sha256_bit_col120.clone()
                + (sha256_bit_col121.clone() * M31_2.clone()))
                + (sha256_bit_col122.clone() * M31_4.clone()))
                + (sha256_bit_col123.clone() * M31_8.clone()))
                + (sha256_bit_col124.clone() * M31_16.clone()))
                + (sha256_bit_col125.clone() * M31_32.clone()))
                + (sha256_bit_col126.clone() * M31_64.clone()))
                + (sha256_bit_col127.clone() * M31_128.clone()))
                + (sha256_bit_col128.clone() * M31_256.clone()))
                + (sha256_bit_col129.clone() * M31_512.clone()))
                + (sha256_bit_col130.clone() * M31_1024.clone()))
                + (sha256_bit_col131.clone() * M31_2048.clone()))
                + (sha256_bit_col132.clone() * M31_4096.clone()))
                + (sha256_bit_col133.clone() * M31_8192.clone()))
                + (sha256_bit_col134.clone() * M31_16384.clone()))
                + (sha256_bit_col135.clone() * M31_32768.clone()))
                + (((((((((((((((sha256_bit_col216.clone()
                    + (sha256_bit_col217.clone() * M31_2.clone()))
                    + (sha256_bit_col218.clone() * M31_4.clone()))
                    + (sha256_bit_col219.clone() * M31_8.clone()))
                    + (sha256_bit_col220.clone() * M31_16.clone()))
                    + (sha256_bit_col221.clone() * M31_32.clone()))
                    + (sha256_bit_col222.clone() * M31_64.clone()))
                    + (sha256_bit_col223.clone() * M31_128.clone()))
                    + (sha256_bit_col224.clone() * M31_256.clone()))
                    + (sha256_bit_col225.clone() * M31_512.clone()))
                    + (sha256_bit_col226.clone() * M31_1024.clone()))
                    + (sha256_bit_col227.clone() * M31_2048.clone()))
                    + (sha256_bit_col228.clone() * M31_4096.clone()))
                    + (sha256_bit_col229.clone() * M31_8192.clone()))
                    + (sha256_bit_col230.clone() * M31_16384.clone()))
                    + (sha256_bit_col231.clone() * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col257.clone()
                    + sum_bit_col262.clone())
                    + sum_bit_col241.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col257.clone()
                            * sum_bit_col262.clone())
                            + (sum_bit_col262.clone()
                                * sum_bit_col241.clone()))
                            + (sum_bit_col241.clone()
                                * sum_bit_col257.clone()))))
                    + (((M31_4.clone() * sum_bit_col257.clone())
                        * sum_bit_col262.clone())
                        * sum_bit_col241.clone()))
                    + (((((sum_bit_col258.clone()
                        + sum_bit_col263.clone())
                        + sum_bit_col242.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col258.clone()
                                * sum_bit_col263.clone())
                                + (sum_bit_col263.clone()
                                    * sum_bit_col242.clone()))
                                + (sum_bit_col242.clone()
                                    * sum_bit_col258.clone()))))
                        + (((M31_4.clone() * sum_bit_col258.clone())
                            * sum_bit_col263.clone())
                            * sum_bit_col242.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col259.clone()
                        + sum_bit_col264.clone())
                        + sum_bit_col243.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col259.clone()
                                * sum_bit_col264.clone())
                                + (sum_bit_col264.clone()
                                    * sum_bit_col243.clone()))
                                + (sum_bit_col243.clone()
                                    * sum_bit_col259.clone()))))
                        + (((M31_4.clone() * sum_bit_col259.clone())
                            * sum_bit_col264.clone())
                            * sum_bit_col243.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col260.clone() + sum_bit_col265.clone())
                        + sum_bit_col244.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col260.clone()
                                * sum_bit_col265.clone())
                                + (sum_bit_col265.clone()
                                    * sum_bit_col244.clone()))
                                + (sum_bit_col244.clone()
                                    * sum_bit_col260.clone()))))
                        + (((M31_4.clone() * sum_bit_col260.clone())
                            * sum_bit_col265.clone())
                            * sum_bit_col244.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col261.clone() + sum_bit_col266.clone())
                        + sum_bit_col245.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col261.clone()
                                * sum_bit_col266.clone())
                                + (sum_bit_col266.clone()
                                    * sum_bit_col245.clone()))
                                + (sum_bit_col245.clone()
                                    * sum_bit_col261.clone()))))
                        + (((M31_4.clone() * sum_bit_col261.clone())
                            * sum_bit_col266.clone())
                            * sum_bit_col245.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col262.clone() + sum_bit_col232.clone())
                        + sum_bit_col246.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col262.clone()
                                * sum_bit_col232.clone())
                                + (sum_bit_col232.clone()
                                    * sum_bit_col246.clone()))
                                + (sum_bit_col246.clone()
                                    * sum_bit_col262.clone()))))
                        + (((M31_4.clone() * sum_bit_col262.clone())
                            * sum_bit_col232.clone())
                            * sum_bit_col246.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col263.clone() + sum_bit_col233.clone())
                        + sum_bit_col247.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col263.clone()
                                * sum_bit_col233.clone())
                                + (sum_bit_col233.clone()
                                    * sum_bit_col247.clone()))
                                + (sum_bit_col247.clone()
                                    * sum_bit_col263.clone()))))
                        + (((M31_4.clone() * sum_bit_col263.clone())
                            * sum_bit_col233.clone())
                            * sum_bit_col247.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col264.clone() + sum_bit_col234.clone())
                        + sum_bit_col251.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col264.clone()
                                * sum_bit_col234.clone())
                                + (sum_bit_col234.clone()
                                    * sum_bit_col251.clone()))
                                + (sum_bit_col251.clone()
                                    * sum_bit_col264.clone()))))
                        + (((M31_4.clone() * sum_bit_col264.clone())
                            * sum_bit_col234.clone())
                            * sum_bit_col251.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col265.clone() + sum_bit_col235.clone())
                        + sum_bit_col252.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col265.clone()
                                * sum_bit_col235.clone())
                                + (sum_bit_col235.clone()
                                    * sum_bit_col252.clone()))
                                + (sum_bit_col252.clone()
                                    * sum_bit_col265.clone()))))
                        + (((M31_4.clone() * sum_bit_col265.clone())
                            * sum_bit_col235.clone())
                            * sum_bit_col252.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col266.clone() + sum_bit_col236.clone())
                        + sum_bit_col253.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col266.clone()
                                * sum_bit_col236.clone())
                                + (sum_bit_col236.clone()
                                    * sum_bit_col253.clone()))
                                + (sum_bit_col253.clone()
                                    * sum_bit_col266.clone()))))
                        + (((M31_4.clone() * sum_bit_col266.clone())
                            * sum_bit_col236.clone())
                            * sum_bit_col253.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col232.clone() + sum_bit_col237.clone())
                        + sum_bit_col254.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col232.clone()
                                * sum_bit_col237.clone())
                                + (sum_bit_col237.clone()
                                    * sum_bit_col254.clone()))
                                + (sum_bit_col254.clone()
                                    * sum_bit_col232.clone()))))
                        + (((M31_4.clone() * sum_bit_col232.clone())
                            * sum_bit_col237.clone())
                            * sum_bit_col254.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col233.clone() + sum_bit_col238.clone())
                        + sum_bit_col255.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col233.clone() * sum_bit_col238.clone())
                                + (sum_bit_col238.clone()
                                    * sum_bit_col255.clone()))
                                + (sum_bit_col255.clone()
                                    * sum_bit_col233.clone()))))
                        + (((M31_4.clone() * sum_bit_col233.clone())
                            * sum_bit_col238.clone())
                            * sum_bit_col255.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col234.clone() + sum_bit_col239.clone())
                        + sum_bit_col256.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col234.clone() * sum_bit_col239.clone())
                                + (sum_bit_col239.clone()
                                    * sum_bit_col256.clone()))
                                + (sum_bit_col256.clone() * sum_bit_col234.clone()))))
                        + (((M31_4.clone() * sum_bit_col234.clone())
                            * sum_bit_col239.clone())
                            * sum_bit_col256.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col235.clone() + sum_bit_col240.clone())
                        + sum_bit_col257.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col235.clone() * sum_bit_col240.clone())
                                + (sum_bit_col240.clone() * sum_bit_col257.clone()))
                                + (sum_bit_col257.clone() * sum_bit_col235.clone()))))
                        + (((M31_4.clone() * sum_bit_col235.clone())
                            * sum_bit_col240.clone())
                            * sum_bit_col257.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col236.clone() + sum_bit_col241.clone())
                        + sum_bit_col258.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col236.clone() * sum_bit_col241.clone())
                                + (sum_bit_col241.clone() * sum_bit_col258.clone()))
                                + (sum_bit_col258.clone() * sum_bit_col236.clone()))))
                        + (((M31_4.clone() * sum_bit_col236.clone())
                            * sum_bit_col241.clone())
                            * sum_bit_col258.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col237.clone() + sum_bit_col242.clone())
                        + sum_bit_col259.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col237.clone() * sum_bit_col242.clone())
                                + (sum_bit_col242.clone() * sum_bit_col259.clone()))
                                + (sum_bit_col259.clone() * sum_bit_col237.clone()))))
                        + (((M31_4.clone() * sum_bit_col237.clone())
                            * sum_bit_col242.clone())
                            * sum_bit_col259.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col184.clone()
                    + (sum_bit_col251.clone()
                        * (sha256_bit_col152.clone()
                            - sha256_bit_col184.clone())))
                    + ((sha256_bit_col185.clone()
                        + (sum_bit_col252.clone()
                            * (sha256_bit_col153.clone()
                                - sha256_bit_col185.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col186.clone()
                        + (sum_bit_col253.clone()
                            * (sha256_bit_col154.clone()
                                - sha256_bit_col186.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col187.clone()
                        + (sum_bit_col254.clone()
                            * (sha256_bit_col155.clone()
                                - sha256_bit_col187.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col188.clone()
                        + (sum_bit_col255.clone()
                            * (sha256_bit_col156.clone()
                                - sha256_bit_col188.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col189.clone()
                        + (sum_bit_col256.clone()
                            * (sha256_bit_col157.clone()
                                - sha256_bit_col189.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col190.clone()
                        + (sum_bit_col257.clone()
                            * (sha256_bit_col158.clone()
                                - sha256_bit_col190.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col191.clone()
                        + (sum_bit_col258.clone()
                            * (sha256_bit_col159.clone()
                                - sha256_bit_col191.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col192.clone()
                        + (sum_bit_col259.clone()
                            * (sha256_bit_col160.clone()
                                - sha256_bit_col192.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col193.clone()
                        + (sum_bit_col260.clone()
                            * (sha256_bit_col161.clone()
                                - sha256_bit_col193.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col194.clone()
                        + (sum_bit_col261.clone()
                            * (sha256_bit_col162.clone()
                                - sha256_bit_col194.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col195.clone()
                        + (sum_bit_col262.clone()
                            * (sha256_bit_col163.clone() - sha256_bit_col195.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col196.clone()
                        + (sum_bit_col263.clone()
                            * (sha256_bit_col164.clone() - sha256_bit_col196.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col197.clone()
                        + (sum_bit_col264.clone()
                            * (sha256_bit_col165.clone() - sha256_bit_col197.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col198.clone()
                        + (sum_bit_col265.clone()
                            * (sha256_bit_col166.clone() - sha256_bit_col198.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col199.clone()
                        + (sum_bit_col266.clone()
                            * (sha256_bit_col167.clone() - sha256_bit_col199.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_hi_1.clone())
                + input_w_1_limb_1_col19.clone())
                + ((carry_lo_bit_col324.clone()
                    + (carry_lo_bit_col325.clone() * M31_2.clone()))
                    + (carry_lo_bit_col326.clone() * M31_4.clone())))
                - (((((((((((((((sum_bit_col327.clone()
                    + (sum_bit_col328.clone() * M31_2.clone()))
                    + (sum_bit_col329.clone() * M31_4.clone()))
                    + (sum_bit_col330.clone() * M31_8.clone()))
                    + (sum_bit_col331.clone() * M31_16.clone()))
                    + (sum_bit_col332.clone() * M31_32.clone()))
                    + (sum_bit_col333.clone() * M31_64.clone()))
                    + (sum_bit_col334.clone() * M31_128.clone()))
                    + (sum_bit_col335.clone() * M31_256.clone()))
                    + (sum_bit_col336.clone() * M31_512.clone()))
                    + (sum_bit_col337.clone() * M31_1024.clone()))
                    + (sum_bit_col338.clone() * M31_2048.clone()))
                    + (sum_bit_col339.clone() * M31_4096.clone()))
                    + (sum_bit_col340.clone() * M31_8192.clone()))
                    + (sum_bit_col341.clone() * M31_16384.clone()))
                    + (sum_bit_col342.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_hi_bit_col343.clone()
                        + (carry_hi_bit_col344.clone() * M31_2.clone()))
                        + (carry_hi_bit_col345.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col346.clone() * (sum_bit_col346.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col347.clone() * (sum_bit_col347.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col348.clone() * (sum_bit_col348.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col349.clone() * (sum_bit_col349.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col350.clone() * (sum_bit_col350.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col351.clone() * (sum_bit_col351.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col352.clone() * (sum_bit_col352.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col353.clone() * (sum_bit_col353.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col354.clone() * (sum_bit_col354.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col355.clone() * (sum_bit_col355.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col356.clone() * (sum_bit_col356.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col357.clone() * (sum_bit_col357.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col358.clone() * (sum_bit_col358.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col359.clone() * (sum_bit_col359.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col360.clone() * (sum_bit_col360.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col361.clone() * (sum_bit_col361.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col362.clone() * (carry_lo_bit_col362.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col363.clone() * (carry_lo_bit_col363.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col364.clone() * (carry_lo_bit_col364.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            (((((((((((((((((((((((sha256_bit_col200.clone()
                + (sha256_bit_col201.clone() * M31_2.clone()))
                + (sha256_bit_col202.clone() * M31_4.clone()))
                + (sha256_bit_col203.clone() * M31_8.clone()))
                + (sha256_bit_col204.clone() * M31_16.clone()))
                + (sha256_bit_col205.clone() * M31_32.clone()))
                + (sha256_bit_col206.clone() * M31_64.clone()))
                + (sha256_bit_col207.clone() * M31_128.clone()))
                + (sha256_bit_col208.clone() * M31_256.clone()))
                + (sha256_bit_col209.clone() * M31_512.clone()))
                + (sha256_bit_col210.clone() * M31_1024.clone()))
                + (sha256_bit_col211.clone() * M31_2048.clone()))
                + (sha256_bit_col212.clone() * M31_4096.clone()))
                + (sha256_bit_col213.clone() * M31_8192.clone()))
                + (sha256_bit_col214.clone() * M31_16384.clone()))
                + (sha256_bit_col215.clone() * M31_32768.clone()))
                + (((((((((((((((((((sum_bit_col238.clone()
                    + sum_bit_col243.clone())
                    + sum_bit_col260.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col238.clone()
                            * sum_bit_col243.clone())
                            + (sum_bit_col243.clone()
                                * sum_bit_col260.clone()))
                            + (sum_bit_col260.clone()
                                * sum_bit_col238.clone()))))
                    + (((M31_4.clone() * sum_bit_col238.clone())
                        * sum_bit_col243.clone())
                        * sum_bit_col260.clone()))
                    + (((((sum_bit_col239.clone()
                        + sum_bit_col244.clone())
                        + sum_bit_col261.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col239.clone()
                                * sum_bit_col244.clone())
                                + (sum_bit_col244.clone()
                                    * sum_bit_col261.clone()))
                                + (sum_bit_col261.clone()
                                    * sum_bit_col239.clone()))))
                        + (((M31_4.clone() * sum_bit_col239.clone())
                            * sum_bit_col244.clone())
                            * sum_bit_col261.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col240.clone()
                        + sum_bit_col245.clone())
                        + sum_bit_col262.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col240.clone()
                                * sum_bit_col245.clone())
                                + (sum_bit_col245.clone()
                                    * sum_bit_col262.clone()))
                                + (sum_bit_col262.clone()
                                    * sum_bit_col240.clone()))))
                        + (((M31_4.clone() * sum_bit_col240.clone())
                            * sum_bit_col245.clone())
                            * sum_bit_col262.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col241.clone()
                        + sum_bit_col246.clone())
                        + sum_bit_col263.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col241.clone()
                                * sum_bit_col246.clone())
                                + (sum_bit_col246.clone()
                                    * sum_bit_col263.clone()))
                                + (sum_bit_col263.clone()
                                    * sum_bit_col241.clone()))))
                        + (((M31_4.clone() * sum_bit_col241.clone())
                            * sum_bit_col246.clone())
                            * sum_bit_col263.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col242.clone() + sum_bit_col247.clone())
                        + sum_bit_col264.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col242.clone()
                                * sum_bit_col247.clone())
                                + (sum_bit_col247.clone()
                                    * sum_bit_col264.clone()))
                                + (sum_bit_col264.clone()
                                    * sum_bit_col242.clone()))))
                        + (((M31_4.clone() * sum_bit_col242.clone())
                            * sum_bit_col247.clone())
                            * sum_bit_col264.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col243.clone() + sum_bit_col251.clone())
                        + sum_bit_col265.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col243.clone()
                                * sum_bit_col251.clone())
                                + (sum_bit_col251.clone()
                                    * sum_bit_col265.clone()))
                                + (sum_bit_col265.clone()
                                    * sum_bit_col243.clone()))))
                        + (((M31_4.clone() * sum_bit_col243.clone())
                            * sum_bit_col251.clone())
                            * sum_bit_col265.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col244.clone() + sum_bit_col252.clone())
                        + sum_bit_col266.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col244.clone()
                                * sum_bit_col252.clone())
                                + (sum_bit_col252.clone()
                                    * sum_bit_col266.clone()))
                                + (sum_bit_col266.clone()
                                    * sum_bit_col244.clone()))))
                        + (((M31_4.clone() * sum_bit_col244.clone())
                            * sum_bit_col252.clone())
                            * sum_bit_col266.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col245.clone() + sum_bit_col253.clone())
                        + sum_bit_col232.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col245.clone()
                                * sum_bit_col253.clone())
                                + (sum_bit_col253.clone()
                                    * sum_bit_col232.clone()))
                                + (sum_bit_col232.clone()
                                    * sum_bit_col245.clone()))))
                        + (((M31_4.clone() * sum_bit_col245.clone())
                            * sum_bit_col253.clone())
                            * sum_bit_col232.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col246.clone() + sum_bit_col254.clone())
                        + sum_bit_col233.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col246.clone()
                                * sum_bit_col254.clone())
                                + (sum_bit_col254.clone()
                                    * sum_bit_col233.clone()))
                                + (sum_bit_col233.clone()
                                    * sum_bit_col246.clone()))))
                        + (((M31_4.clone() * sum_bit_col246.clone())
                            * sum_bit_col254.clone())
                            * sum_bit_col233.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col247.clone() + sum_bit_col255.clone())
                        + sum_bit_col234.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col247.clone()
                                * sum_bit_col255.clone())
                                + (sum_bit_col255.clone()
                                    * sum_bit_col234.clone()))
                                + (sum_bit_col234.clone()
                                    * sum_bit_col247.clone()))))
                        + (((M31_4.clone() * sum_bit_col247.clone())
                            * sum_bit_col255.clone())
                            * sum_bit_col234.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col251.clone() + sum_bit_col256.clone())
                        + sum_bit_col235.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col251.clone()
                                * sum_bit_col256.clone())
                                + (sum_bit_col256.clone()
                                    * sum_bit_col235.clone()))
                                + (sum_bit_col235.clone()
                                    * sum_bit_col251.clone()))))
                        + (((M31_4.clone() * sum_bit_col251.clone())
                            * sum_bit_col256.clone())
                            * sum_bit_col235.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col252.clone() + sum_bit_col257.clone())
                        + sum_bit_col236.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col252.clone()
                                * sum_bit_col257.clone())
                                + (sum_bit_col257.clone()
                                    * sum_bit_col236.clone()))
                                + (sum_bit_col236.clone()
                                    * sum_bit_col252.clone()))))
                        + (((M31_4.clone() * sum_bit_col252.clone())
                            * sum_bit_col257.clone())
                            * sum_bit_col236.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col253.clone() + sum_bit_col258.clone())
                        + sum_bit_col237.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col253.clone() * sum_bit_col258.clone())
                                + (sum_bit_col258.clone()
                                    * sum_bit_col237.clone()))
                                + (sum_bit_col237.clone()
                                    * sum_bit_col253.clone()))))
                        + (((M31_4.clone() * sum_bit_col253.clone())
                            * sum_bit_col258.clone())
                            * sum_bit_col237.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col254.clone() + sum_bit_col259.clone())
                        + sum_bit_col238.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col254.clone() * sum_bit_col259.clone())
                                + (sum_bit_col259.clone()
                                    * sum_bit_col238.clone()))
                                + (sum_bit_col238.clone() * sum_bit_col254.clone()))))
                        + (((M31_4.clone() * sum_bit_col254.clone())
                            * sum_bit_col259.clone())
                            * sum_bit_col238.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col255.clone() + sum_bit_col260.clone())
                        + sum_bit_col239.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col255.clone() * sum_bit_col260.clone())
                                + (sum_bit_col260.clone() * sum_bit_col239.clone()))
                                + (sum_bit_col239.clone() * sum_bit_col255.clone()))))
                        + (((M31_4.clone() * sum_bit_col255.clone())
                            * sum_bit_col260.clone())
                            * sum_bit_col239.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col256.clone() + sum_bit_col261.clone())
                        + sum_bit_col240.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col256.clone() * sum_bit_col261.clone())
                                + (sum_bit_col261.clone() * sum_bit_col240.clone()))
                                + (sum_bit_col240.clone() * sum_bit_col256.clone()))))
                        + (((M31_4.clone() * sum_bit_col256.clone())
                            * sum_bit_col261.clone())
                            * sum_bit_col240.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col168.clone()
                    + (sum_bit_col232.clone()
                        * (sha256_bit_col136.clone()
                            - sha256_bit_col168.clone())))
                    + ((sha256_bit_col169.clone()
                        + (sum_bit_col233.clone()
                            * (sha256_bit_col137.clone()
                                - sha256_bit_col169.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col170.clone()
                        + (sum_bit_col234.clone()
                            * (sha256_bit_col138.clone()
                                - sha256_bit_col170.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col171.clone()
                        + (sum_bit_col235.clone()
                            * (sha256_bit_col139.clone()
                                - sha256_bit_col171.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col172.clone()
                        + (sum_bit_col236.clone()
                            * (sha256_bit_col140.clone()
                                - sha256_bit_col172.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col173.clone()
                        + (sum_bit_col237.clone()
                            * (sha256_bit_col141.clone()
                                - sha256_bit_col173.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col174.clone()
                        + (sum_bit_col238.clone()
                            * (sha256_bit_col142.clone()
                                - sha256_bit_col174.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col175.clone()
                        + (sum_bit_col239.clone()
                            * (sha256_bit_col143.clone()
                                - sha256_bit_col175.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col176.clone()
                        + (sum_bit_col240.clone()
                            * (sha256_bit_col144.clone()
                                - sha256_bit_col176.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col177.clone()
                        + (sum_bit_col241.clone()
                            * (sha256_bit_col145.clone()
                                - sha256_bit_col177.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col178.clone()
                        + (sum_bit_col242.clone()
                            * (sha256_bit_col146.clone()
                                - sha256_bit_col178.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col179.clone()
                        + (sum_bit_col243.clone()
                            * (sha256_bit_col147.clone()
                                - sha256_bit_col179.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col180.clone()
                        + (sum_bit_col244.clone()
                            * (sha256_bit_col148.clone() - sha256_bit_col180.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col181.clone()
                        + (sum_bit_col245.clone()
                            * (sha256_bit_col149.clone() - sha256_bit_col181.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col182.clone()
                        + (sum_bit_col246.clone()
                            * (sha256_bit_col150.clone() - sha256_bit_col182.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col183.clone()
                        + (sum_bit_col247.clone()
                            * (sha256_bit_col151.clone() - sha256_bit_col183.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_lo_1.clone())
                + input_w_1_limb_0_col18.clone())
                + (((((((((((((((((((sum_bit_col272.clone()
                    + sum_bit_col283.clone())
                    + sum_bit_col295.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col272.clone()
                            * sum_bit_col283.clone())
                            + (sum_bit_col283.clone()
                                * sum_bit_col295.clone()))
                            + (sum_bit_col295.clone()
                                * sum_bit_col272.clone()))))
                    + (((M31_4.clone() * sum_bit_col272.clone())
                        * sum_bit_col283.clone())
                        * sum_bit_col295.clone()))
                    + (((((sum_bit_col273.clone() + sum_bit_col284.clone())
                        + sum_bit_col296.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col273.clone()
                                * sum_bit_col284.clone())
                                + (sum_bit_col284.clone()
                                    * sum_bit_col296.clone()))
                                + (sum_bit_col296.clone()
                                    * sum_bit_col273.clone()))))
                        + (((M31_4.clone() * sum_bit_col273.clone())
                            * sum_bit_col284.clone())
                            * sum_bit_col296.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col274.clone() + sum_bit_col285.clone())
                        + sum_bit_col297.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col274.clone()
                                * sum_bit_col285.clone())
                                + (sum_bit_col285.clone()
                                    * sum_bit_col297.clone()))
                                + (sum_bit_col297.clone()
                                    * sum_bit_col274.clone()))))
                        + (((M31_4.clone() * sum_bit_col274.clone())
                            * sum_bit_col285.clone())
                            * sum_bit_col297.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col275.clone() + sum_bit_col289.clone())
                        + sum_bit_col298.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col275.clone()
                                * sum_bit_col289.clone())
                                + (sum_bit_col289.clone()
                                    * sum_bit_col298.clone()))
                                + (sum_bit_col298.clone()
                                    * sum_bit_col275.clone()))))
                        + (((M31_4.clone() * sum_bit_col275.clone())
                            * sum_bit_col289.clone())
                            * sum_bit_col298.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col276.clone() + sum_bit_col290.clone())
                        + sum_bit_col299.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col276.clone()
                                * sum_bit_col290.clone())
                                + (sum_bit_col290.clone()
                                    * sum_bit_col299.clone()))
                                + (sum_bit_col299.clone()
                                    * sum_bit_col276.clone()))))
                        + (((M31_4.clone() * sum_bit_col276.clone())
                            * sum_bit_col290.clone())
                            * sum_bit_col299.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col277.clone() + sum_bit_col291.clone())
                        + sum_bit_col300.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col277.clone()
                                * sum_bit_col291.clone())
                                + (sum_bit_col291.clone()
                                    * sum_bit_col300.clone()))
                                + (sum_bit_col300.clone()
                                    * sum_bit_col277.clone()))))
                        + (((M31_4.clone() * sum_bit_col277.clone())
                            * sum_bit_col291.clone())
                            * sum_bit_col300.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col278.clone() + sum_bit_col292.clone())
                        + sum_bit_col301.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col278.clone()
                                * sum_bit_col292.clone())
                                + (sum_bit_col292.clone()
                                    * sum_bit_col301.clone()))
                                + (sum_bit_col301.clone()
                                    * sum_bit_col278.clone()))))
                        + (((M31_4.clone() * sum_bit_col278.clone())
                            * sum_bit_col292.clone())
                            * sum_bit_col301.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col279.clone() + sum_bit_col293.clone())
                        + sum_bit_col302.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col279.clone()
                                * sum_bit_col293.clone())
                                + (sum_bit_col293.clone()
                                    * sum_bit_col302.clone()))
                                + (sum_bit_col302.clone()
                                    * sum_bit_col279.clone()))))
                        + (((M31_4.clone() * sum_bit_col279.clone())
                            * sum_bit_col293.clone())
                            * sum_bit_col302.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col280.clone() + sum_bit_col294.clone())
                        + sum_bit_col303.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col280.clone() * sum_bit_col294.clone())
                                + (sum_bit_col294.clone()
                                    * sum_bit_col303.clone()))
                                + (sum_bit_col303.clone()
                                    * sum_bit_col280.clone()))))
                        + (((M31_4.clone() * sum_bit_col280.clone())
                            * sum_bit_col294.clone())
                            * sum_bit_col303.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col281.clone() + sum_bit_col295.clone())
                        + sum_bit_col304.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col281.clone() * sum_bit_col295.clone())
                                + (sum_bit_col295.clone()
                                    * sum_bit_col304.clone()))
                                + (sum_bit_col304.clone() * sum_bit_col281.clone()))))
                        + (((M31_4.clone() * sum_bit_col281.clone())
                            * sum_bit_col295.clone())
                            * sum_bit_col304.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col282.clone() + sum_bit_col296.clone())
                        + sum_bit_col270.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col282.clone() * sum_bit_col296.clone())
                                + (sum_bit_col296.clone() * sum_bit_col270.clone()))
                                + (sum_bit_col270.clone() * sum_bit_col282.clone()))))
                        + (((M31_4.clone() * sum_bit_col282.clone())
                            * sum_bit_col296.clone())
                            * sum_bit_col270.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col283.clone() + sum_bit_col297.clone())
                        + sum_bit_col271.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col283.clone() * sum_bit_col297.clone())
                                + (sum_bit_col297.clone() * sum_bit_col271.clone()))
                                + (sum_bit_col271.clone() * sum_bit_col283.clone()))))
                        + (((M31_4.clone() * sum_bit_col283.clone())
                            * sum_bit_col297.clone())
                            * sum_bit_col271.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col284.clone() + sum_bit_col298.clone())
                        + sum_bit_col272.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col284.clone() * sum_bit_col298.clone())
                                + (sum_bit_col298.clone() * sum_bit_col272.clone()))
                                + (sum_bit_col272.clone() * sum_bit_col284.clone()))))
                        + (((M31_4.clone() * sum_bit_col284.clone())
                            * sum_bit_col298.clone())
                            * sum_bit_col272.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col285.clone() + sum_bit_col299.clone())
                        + sum_bit_col273.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col285.clone() * sum_bit_col299.clone())
                                + (sum_bit_col299.clone() * sum_bit_col273.clone()))
                                + (sum_bit_col273.clone() * sum_bit_col285.clone()))))
                        + (((M31_4.clone() * sum_bit_col285.clone())
                            * sum_bit_col299.clone())
                            * sum_bit_col273.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col289.clone() + sum_bit_col300.clone())
                        + sum_bit_col274.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col289.clone() * sum_bit_col300.clone())
                                + (sum_bit_col300.clone() * sum_bit_col274.clone()))
                                + (sum_bit_col274.clone() * sum_bit_col289.clone()))))
                        + (((M31_4.clone() * sum_bit_col289.clone())
                            * sum_bit_col300.clone())
                            * sum_bit_col274.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col290.clone() + sum_bit_col301.clone())
                        + sum_bit_col275.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col290.clone() * sum_bit_col301.clone())
                                + (sum_bit_col301.clone() * sum_bit_col275.clone()))
                                + (sum_bit_col275.clone() * sum_bit_col290.clone()))))
                        + (((M31_4.clone() * sum_bit_col290.clone())
                            * sum_bit_col301.clone())
                            * sum_bit_col275.clone()))
                        * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col270.clone()
                    * sha256_bit_col40.clone())
                    + (sha256_bit_col40.clone() * sha256_bit_col72.clone()))
                    + (sha256_bit_col72.clone() * sum_bit_col270.clone()))
                    - (((M31_2.clone() * sum_bit_col270.clone())
                        * sha256_bit_col40.clone())
                        * sha256_bit_col72.clone()))
                    + (((((sum_bit_col271.clone() * sha256_bit_col41.clone())
                        + (sha256_bit_col41.clone()
                            * sha256_bit_col73.clone()))
                        + (sha256_bit_col73.clone() * sum_bit_col271.clone()))
                        - (((M31_2.clone() * sum_bit_col271.clone())
                            * sha256_bit_col41.clone())
                            * sha256_bit_col73.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col272.clone() * sha256_bit_col42.clone())
                        + (sha256_bit_col42.clone()
                            * sha256_bit_col74.clone()))
                        + (sha256_bit_col74.clone() * sum_bit_col272.clone()))
                        - (((M31_2.clone() * sum_bit_col272.clone())
                            * sha256_bit_col42.clone())
                            * sha256_bit_col74.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col273.clone() * sha256_bit_col43.clone())
                        + (sha256_bit_col43.clone() * sha256_bit_col75.clone()))
                        + (sha256_bit_col75.clone() * sum_bit_col273.clone()))
                        - (((M31_2.clone() * sum_bit_col273.clone())
                            * sha256_bit_col43.clone())
                            * sha256_bit_col75.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col274.clone() * sha256_bit_col44.clone())
                        + (sha256_bit_col44.clone() * sha256_bit_col76.clone()))
                        + (sha256_bit_col76.clone() * sum_bit_col274.clone()))
                        - (((M31_2.clone() * sum_bit_col274.clone())
                            * sha256_bit_col44.clone())
                            * sha256_bit_col76.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col275.clone() * sha256_bit_col45.clone())
                        + (sha256_bit_col45.clone() * sha256_bit_col77.clone()))
                        + (sha256_bit_col77.clone() * sum_bit_col275.clone()))
                        - (((M31_2.clone() * sum_bit_col275.clone())
                            * sha256_bit_col45.clone())
                            * sha256_bit_col77.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col276.clone() * sha256_bit_col46.clone())
                        + (sha256_bit_col46.clone() * sha256_bit_col78.clone()))
                        + (sha256_bit_col78.clone() * sum_bit_col276.clone()))
                        - (((M31_2.clone() * sum_bit_col276.clone())
                            * sha256_bit_col46.clone())
                            * sha256_bit_col78.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col277.clone() * sha256_bit_col47.clone())
                        + (sha256_bit_col47.clone() * sha256_bit_col79.clone()))
                        + (sha256_bit_col79.clone() * sum_bit_col277.clone()))
                        - (((M31_2.clone() * sum_bit_col277.clone())
                            * sha256_bit_col47.clone())
                            * sha256_bit_col79.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col278.clone() * sha256_bit_col48.clone())
                        + (sha256_bit_col48.clone() * sha256_bit_col80.clone()))
                        + (sha256_bit_col80.clone() * sum_bit_col278.clone()))
                        - (((M31_2.clone() * sum_bit_col278.clone())
                            * sha256_bit_col48.clone())
                            * sha256_bit_col80.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col279.clone() * sha256_bit_col49.clone())
                        + (sha256_bit_col49.clone() * sha256_bit_col81.clone()))
                        + (sha256_bit_col81.clone() * sum_bit_col279.clone()))
                        - (((M31_2.clone() * sum_bit_col279.clone())
                            * sha256_bit_col49.clone())
                            * sha256_bit_col81.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col280.clone() * sha256_bit_col50.clone())
                        + (sha256_bit_col50.clone() * sha256_bit_col82.clone()))
                        + (sha256_bit_col82.clone() * sum_bit_col280.clone()))
                        - (((M31_2.clone() * sum_bit_col280.clone())
                            * sha256_bit_col50.clone())
                            * sha256_bit_col82.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col281.clone() * sha256_bit_col51.clone())
                        + (sha256_bit_col51.clone() * sha256_bit_col83.clone()))
                        + (sha256_bit_col83.clone() * sum_bit_col281.clone()))
                        - (((M31_2.clone() * sum_bit_col281.clone())
                            * sha256_bit_col51.clone())
                            * sha256_bit_col83.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col282.clone() * sha256_bit_col52.clone())
                        + (sha256_bit_col52.clone() * sha256_bit_col84.clone()))
                        + (sha256_bit_col84.clone() * sum_bit_col282.clone()))
                        - (((M31_2.clone() * sum_bit_col282.clone())
                            * sha256_bit_col52.clone())
                            * sha256_bit_col84.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col283.clone() * sha256_bit_col53.clone())
                        + (sha256_bit_col53.clone() * sha256_bit_col85.clone()))
                        + (sha256_bit_col85.clone() * sum_bit_col283.clone()))
                        - (((M31_2.clone() * sum_bit_col283.clone())
                            * sha256_bit_col53.clone())
                            * sha256_bit_col85.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col284.clone() * sha256_bit_col54.clone())
                        + (sha256_bit_col54.clone() * sha256_bit_col86.clone()))
                        + (sha256_bit_col86.clone() * sum_bit_col284.clone()))
                        - (((M31_2.clone() * sum_bit_col284.clone())
                            * sha256_bit_col54.clone())
                            * sha256_bit_col86.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col285.clone() * sha256_bit_col55.clone())
                        + (sha256_bit_col55.clone() * sha256_bit_col87.clone()))
                        + (sha256_bit_col87.clone() * sum_bit_col285.clone()))
                        - (((M31_2.clone() * sum_bit_col285.clone())
                            * sha256_bit_col55.clone())
                            * sha256_bit_col87.clone()))
                        * M31_32768.clone())))
                - (((((((((((((((sum_bit_col346.clone()
                    + (sum_bit_col347.clone() * M31_2.clone()))
                    + (sum_bit_col348.clone() * M31_4.clone()))
                    + (sum_bit_col349.clone() * M31_8.clone()))
                    + (sum_bit_col350.clone() * M31_16.clone()))
                    + (sum_bit_col351.clone() * M31_32.clone()))
                    + (sum_bit_col352.clone() * M31_64.clone()))
                    + (sum_bit_col353.clone() * M31_128.clone()))
                    + (sum_bit_col354.clone() * M31_256.clone()))
                    + (sum_bit_col355.clone() * M31_512.clone()))
                    + (sum_bit_col356.clone() * M31_1024.clone()))
                    + (sum_bit_col357.clone() * M31_2048.clone()))
                    + (sum_bit_col358.clone() * M31_4096.clone()))
                    + (sum_bit_col359.clone() * M31_8192.clone()))
                    + (sum_bit_col360.clone() * M31_16384.clone()))
                    + (sum_bit_col361.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_lo_bit_col362.clone()
                        + (carry_lo_bit_col363.clone() * M31_2.clone()))
                        + (carry_lo_bit_col364.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col365.clone() * (sum_bit_col365.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col366.clone() * (sum_bit_col366.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col367.clone() * (sum_bit_col367.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col368.clone() * (sum_bit_col368.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col369.clone() * (sum_bit_col369.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col370.clone() * (sum_bit_col370.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col371.clone() * (sum_bit_col371.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col372.clone() * (sum_bit_col372.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col373.clone() * (sum_bit_col373.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col374.clone() * (sum_bit_col374.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col375.clone() * (sum_bit_col375.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col376.clone() * (sum_bit_col376.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col377.clone() * (sum_bit_col377.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col378.clone() * (sum_bit_col378.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col379.clone() * (sum_bit_col379.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col380.clone() * (sum_bit_col380.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col381.clone() * (carry_hi_bit_col381.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col382.clone() * (carry_hi_bit_col382.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col383.clone() * (carry_hi_bit_col383.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            ((((((((((((((((((((((((sha256_bit_col216.clone()
                + (sha256_bit_col217.clone() * M31_2.clone()))
                + (sha256_bit_col218.clone() * M31_4.clone()))
                + (sha256_bit_col219.clone() * M31_8.clone()))
                + (sha256_bit_col220.clone() * M31_16.clone()))
                + (sha256_bit_col221.clone() * M31_32.clone()))
                + (sha256_bit_col222.clone() * M31_64.clone()))
                + (sha256_bit_col223.clone() * M31_128.clone()))
                + (sha256_bit_col224.clone() * M31_256.clone()))
                + (sha256_bit_col225.clone() * M31_512.clone()))
                + (sha256_bit_col226.clone() * M31_1024.clone()))
                + (sha256_bit_col227.clone() * M31_2048.clone()))
                + (sha256_bit_col228.clone() * M31_4096.clone()))
                + (sha256_bit_col229.clone() * M31_8192.clone()))
                + (sha256_bit_col230.clone() * M31_16384.clone()))
                + (sha256_bit_col231.clone() * M31_32768.clone()))
                + (((((((((((((((((((sum_bit_col257.clone()
                    + sum_bit_col262.clone())
                    + sum_bit_col241.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col257.clone()
                            * sum_bit_col262.clone())
                            + (sum_bit_col262.clone()
                                * sum_bit_col241.clone()))
                            + (sum_bit_col241.clone()
                                * sum_bit_col257.clone()))))
                    + (((M31_4.clone() * sum_bit_col257.clone())
                        * sum_bit_col262.clone())
                        * sum_bit_col241.clone()))
                    + (((((sum_bit_col258.clone()
                        + sum_bit_col263.clone())
                        + sum_bit_col242.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col258.clone()
                                * sum_bit_col263.clone())
                                + (sum_bit_col263.clone()
                                    * sum_bit_col242.clone()))
                                + (sum_bit_col242.clone()
                                    * sum_bit_col258.clone()))))
                        + (((M31_4.clone() * sum_bit_col258.clone())
                            * sum_bit_col263.clone())
                            * sum_bit_col242.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col259.clone()
                        + sum_bit_col264.clone())
                        + sum_bit_col243.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col259.clone()
                                * sum_bit_col264.clone())
                                + (sum_bit_col264.clone()
                                    * sum_bit_col243.clone()))
                                + (sum_bit_col243.clone()
                                    * sum_bit_col259.clone()))))
                        + (((M31_4.clone() * sum_bit_col259.clone())
                            * sum_bit_col264.clone())
                            * sum_bit_col243.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col260.clone()
                        + sum_bit_col265.clone())
                        + sum_bit_col244.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col260.clone()
                                * sum_bit_col265.clone())
                                + (sum_bit_col265.clone()
                                    * sum_bit_col244.clone()))
                                + (sum_bit_col244.clone()
                                    * sum_bit_col260.clone()))))
                        + (((M31_4.clone() * sum_bit_col260.clone())
                            * sum_bit_col265.clone())
                            * sum_bit_col244.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col261.clone()
                        + sum_bit_col266.clone())
                        + sum_bit_col245.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col261.clone()
                                * sum_bit_col266.clone())
                                + (sum_bit_col266.clone()
                                    * sum_bit_col245.clone()))
                                + (sum_bit_col245.clone()
                                    * sum_bit_col261.clone()))))
                        + (((M31_4.clone() * sum_bit_col261.clone())
                            * sum_bit_col266.clone())
                            * sum_bit_col245.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col262.clone() + sum_bit_col232.clone())
                        + sum_bit_col246.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col262.clone()
                                * sum_bit_col232.clone())
                                + (sum_bit_col232.clone()
                                    * sum_bit_col246.clone()))
                                + (sum_bit_col246.clone()
                                    * sum_bit_col262.clone()))))
                        + (((M31_4.clone() * sum_bit_col262.clone())
                            * sum_bit_col232.clone())
                            * sum_bit_col246.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col263.clone() + sum_bit_col233.clone())
                        + sum_bit_col247.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col263.clone()
                                * sum_bit_col233.clone())
                                + (sum_bit_col233.clone()
                                    * sum_bit_col247.clone()))
                                + (sum_bit_col247.clone()
                                    * sum_bit_col263.clone()))))
                        + (((M31_4.clone() * sum_bit_col263.clone())
                            * sum_bit_col233.clone())
                            * sum_bit_col247.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col264.clone() + sum_bit_col234.clone())
                        + sum_bit_col251.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col264.clone()
                                * sum_bit_col234.clone())
                                + (sum_bit_col234.clone()
                                    * sum_bit_col251.clone()))
                                + (sum_bit_col251.clone()
                                    * sum_bit_col264.clone()))))
                        + (((M31_4.clone() * sum_bit_col264.clone())
                            * sum_bit_col234.clone())
                            * sum_bit_col251.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col265.clone() + sum_bit_col235.clone())
                        + sum_bit_col252.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col265.clone()
                                * sum_bit_col235.clone())
                                + (sum_bit_col235.clone()
                                    * sum_bit_col252.clone()))
                                + (sum_bit_col252.clone()
                                    * sum_bit_col265.clone()))))
                        + (((M31_4.clone() * sum_bit_col265.clone())
                            * sum_bit_col235.clone())
                            * sum_bit_col252.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col266.clone() + sum_bit_col236.clone())
                        + sum_bit_col253.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col266.clone()
                                * sum_bit_col236.clone())
                                + (sum_bit_col236.clone()
                                    * sum_bit_col253.clone()))
                                + (sum_bit_col253.clone()
                                    * sum_bit_col266.clone()))))
                        + (((M31_4.clone() * sum_bit_col266.clone())
                            * sum_bit_col236.clone())
                            * sum_bit_col253.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col232.clone() + sum_bit_col237.clone())
                        + sum_bit_col254.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col232.clone()
                                * sum_bit_col237.clone())
                                + (sum_bit_col237.clone()
                                    * sum_bit_col254.clone()))
                                + (sum_bit_col254.clone()
                                    * sum_bit_col232.clone()))))
                        + (((M31_4.clone() * sum_bit_col232.clone())
                            * sum_bit_col237.clone())
                            * sum_bit_col254.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col233.clone() + sum_bit_col238.clone())
                        + sum_bit_col255.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col233.clone()
                                * sum_bit_col238.clone())
                                + (sum_bit_col238.clone()
                                    * sum_bit_col255.clone()))
                                + (sum_bit_col255.clone()
                                    * sum_bit_col233.clone()))))
                        + (((M31_4.clone() * sum_bit_col233.clone())
                            * sum_bit_col238.clone())
                            * sum_bit_col255.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col234.clone() + sum_bit_col239.clone())
                        + sum_bit_col256.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col234.clone()
                                * sum_bit_col239.clone())
                                + (sum_bit_col239.clone()
                                    * sum_bit_col256.clone()))
                                + (sum_bit_col256.clone()
                                    * sum_bit_col234.clone()))))
                        + (((M31_4.clone() * sum_bit_col234.clone())
                            * sum_bit_col239.clone())
                            * sum_bit_col256.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col235.clone() + sum_bit_col240.clone())
                        + sum_bit_col257.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col235.clone() * sum_bit_col240.clone())
                                + (sum_bit_col240.clone()
                                    * sum_bit_col257.clone()))
                                + (sum_bit_col257.clone()
                                    * sum_bit_col235.clone()))))
                        + (((M31_4.clone() * sum_bit_col235.clone())
                            * sum_bit_col240.clone())
                            * sum_bit_col257.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col236.clone() + sum_bit_col241.clone())
                        + sum_bit_col258.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col236.clone() * sum_bit_col241.clone())
                                + (sum_bit_col241.clone()
                                    * sum_bit_col258.clone()))
                                + (sum_bit_col258.clone() * sum_bit_col236.clone()))))
                        + (((M31_4.clone() * sum_bit_col236.clone())
                            * sum_bit_col241.clone())
                            * sum_bit_col258.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col237.clone() + sum_bit_col242.clone())
                        + sum_bit_col259.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col237.clone() * sum_bit_col242.clone())
                                + (sum_bit_col242.clone() * sum_bit_col259.clone()))
                                + (sum_bit_col259.clone() * sum_bit_col237.clone()))))
                        + (((M31_4.clone() * sum_bit_col237.clone())
                            * sum_bit_col242.clone())
                            * sum_bit_col259.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col184.clone()
                    + (sum_bit_col251.clone()
                        * (sha256_bit_col152.clone()
                            - sha256_bit_col184.clone())))
                    + ((sha256_bit_col185.clone()
                        + (sum_bit_col252.clone()
                            * (sha256_bit_col153.clone()
                                - sha256_bit_col185.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col186.clone()
                        + (sum_bit_col253.clone()
                            * (sha256_bit_col154.clone()
                                - sha256_bit_col186.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col187.clone()
                        + (sum_bit_col254.clone()
                            * (sha256_bit_col155.clone()
                                - sha256_bit_col187.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col188.clone()
                        + (sum_bit_col255.clone()
                            * (sha256_bit_col156.clone()
                                - sha256_bit_col188.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col189.clone()
                        + (sum_bit_col256.clone()
                            * (sha256_bit_col157.clone()
                                - sha256_bit_col189.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col190.clone()
                        + (sum_bit_col257.clone()
                            * (sha256_bit_col158.clone()
                                - sha256_bit_col190.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col191.clone()
                        + (sum_bit_col258.clone()
                            * (sha256_bit_col159.clone()
                                - sha256_bit_col191.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col192.clone()
                        + (sum_bit_col259.clone()
                            * (sha256_bit_col160.clone()
                                - sha256_bit_col192.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col193.clone()
                        + (sum_bit_col260.clone()
                            * (sha256_bit_col161.clone()
                                - sha256_bit_col193.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col194.clone()
                        + (sum_bit_col261.clone()
                            * (sha256_bit_col162.clone()
                                - sha256_bit_col194.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col195.clone()
                        + (sum_bit_col262.clone()
                            * (sha256_bit_col163.clone()
                                - sha256_bit_col195.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col196.clone()
                        + (sum_bit_col263.clone()
                            * (sha256_bit_col164.clone()
                                - sha256_bit_col196.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col197.clone()
                        + (sum_bit_col264.clone()
                            * (sha256_bit_col165.clone() - sha256_bit_col197.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col198.clone()
                        + (sum_bit_col265.clone()
                            * (sha256_bit_col166.clone() - sha256_bit_col198.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col199.clone()
                        + (sum_bit_col266.clone()
                            * (sha256_bit_col167.clone() - sha256_bit_col199.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_hi_1.clone())
                + input_w_1_limb_1_col19.clone())
                + (((((((((((((((((((sum_bit_col291.clone()
                    + sum_bit_col302.clone())
                    + sum_bit_col276.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col291.clone()
                            * sum_bit_col302.clone())
                            + (sum_bit_col302.clone()
                                * sum_bit_col276.clone()))
                            + (sum_bit_col276.clone()
                                * sum_bit_col291.clone()))))
                    + (((M31_4.clone() * sum_bit_col291.clone())
                        * sum_bit_col302.clone())
                        * sum_bit_col276.clone()))
                    + (((((sum_bit_col292.clone() + sum_bit_col303.clone())
                        + sum_bit_col277.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col292.clone()
                                * sum_bit_col303.clone())
                                + (sum_bit_col303.clone()
                                    * sum_bit_col277.clone()))
                                + (sum_bit_col277.clone()
                                    * sum_bit_col292.clone()))))
                        + (((M31_4.clone() * sum_bit_col292.clone())
                            * sum_bit_col303.clone())
                            * sum_bit_col277.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col293.clone() + sum_bit_col304.clone())
                        + sum_bit_col278.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col293.clone()
                                * sum_bit_col304.clone())
                                + (sum_bit_col304.clone()
                                    * sum_bit_col278.clone()))
                                + (sum_bit_col278.clone()
                                    * sum_bit_col293.clone()))))
                        + (((M31_4.clone() * sum_bit_col293.clone())
                            * sum_bit_col304.clone())
                            * sum_bit_col278.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col294.clone() + sum_bit_col270.clone())
                        + sum_bit_col279.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col294.clone()
                                * sum_bit_col270.clone())
                                + (sum_bit_col270.clone()
                                    * sum_bit_col279.clone()))
                                + (sum_bit_col279.clone()
                                    * sum_bit_col294.clone()))))
                        + (((M31_4.clone() * sum_bit_col294.clone())
                            * sum_bit_col270.clone())
                            * sum_bit_col279.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col295.clone() + sum_bit_col271.clone())
                        + sum_bit_col280.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col295.clone()
                                * sum_bit_col271.clone())
                                + (sum_bit_col271.clone()
                                    * sum_bit_col280.clone()))
                                + (sum_bit_col280.clone()
                                    * sum_bit_col295.clone()))))
                        + (((M31_4.clone() * sum_bit_col295.clone())
                            * sum_bit_col271.clone())
                            * sum_bit_col280.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col296.clone() + sum_bit_col272.clone())
                        + sum_bit_col281.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col296.clone()
                                * sum_bit_col272.clone())
                                + (sum_bit_col272.clone()
                                    * sum_bit_col281.clone()))
                                + (sum_bit_col281.clone()
                                    * sum_bit_col296.clone()))))
                        + (((M31_4.clone() * sum_bit_col296.clone())
                            * sum_bit_col272.clone())
                            * sum_bit_col281.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col297.clone() + sum_bit_col273.clone())
                        + sum_bit_col282.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col297.clone()
                                * sum_bit_col273.clone())
                                + (sum_bit_col273.clone()
                                    * sum_bit_col282.clone()))
                                + (sum_bit_col282.clone()
                                    * sum_bit_col297.clone()))))
                        + (((M31_4.clone() * sum_bit_col297.clone())
                            * sum_bit_col273.clone())
                            * sum_bit_col282.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col298.clone() + sum_bit_col274.clone())
                        + sum_bit_col283.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col298.clone()
                                * sum_bit_col274.clone())
                                + (sum_bit_col274.clone()
                                    * sum_bit_col283.clone()))
                                + (sum_bit_col283.clone()
                                    * sum_bit_col298.clone()))))
                        + (((M31_4.clone() * sum_bit_col298.clone())
                            * sum_bit_col274.clone())
                            * sum_bit_col283.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col299.clone() + sum_bit_col275.clone())
                        + sum_bit_col284.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col299.clone()
                                * sum_bit_col275.clone())
                                + (sum_bit_col275.clone()
                                    * sum_bit_col284.clone()))
                                + (sum_bit_col284.clone()
                                    * sum_bit_col299.clone()))))
                        + (((M31_4.clone() * sum_bit_col299.clone())
                            * sum_bit_col275.clone())
                            * sum_bit_col284.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col300.clone() + sum_bit_col276.clone())
                        + sum_bit_col285.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col300.clone() * sum_bit_col276.clone())
                                + (sum_bit_col276.clone()
                                    * sum_bit_col285.clone()))
                                + (sum_bit_col285.clone()
                                    * sum_bit_col300.clone()))))
                        + (((M31_4.clone() * sum_bit_col300.clone())
                            * sum_bit_col276.clone())
                            * sum_bit_col285.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col301.clone() + sum_bit_col277.clone())
                        + sum_bit_col289.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col301.clone() * sum_bit_col277.clone())
                                + (sum_bit_col277.clone()
                                    * sum_bit_col289.clone()))
                                + (sum_bit_col289.clone() * sum_bit_col301.clone()))))
                        + (((M31_4.clone() * sum_bit_col301.clone())
                            * sum_bit_col277.clone())
                            * sum_bit_col289.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col302.clone() + sum_bit_col278.clone())
                        + sum_bit_col290.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col302.clone() * sum_bit_col278.clone())
                                + (sum_bit_col278.clone() * sum_bit_col290.clone()))
                                + (sum_bit_col290.clone() * sum_bit_col302.clone()))))
                        + (((M31_4.clone() * sum_bit_col302.clone())
                            * sum_bit_col278.clone())
                            * sum_bit_col290.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col303.clone() + sum_bit_col279.clone())
                        + sum_bit_col291.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col303.clone() * sum_bit_col279.clone())
                                + (sum_bit_col279.clone() * sum_bit_col291.clone()))
                                + (sum_bit_col291.clone() * sum_bit_col303.clone()))))
                        + (((M31_4.clone() * sum_bit_col303.clone())
                            * sum_bit_col279.clone())
                            * sum_bit_col291.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col304.clone() + sum_bit_col280.clone())
                        + sum_bit_col292.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col304.clone() * sum_bit_col280.clone())
                                + (sum_bit_col280.clone() * sum_bit_col292.clone()))
                                + (sum_bit_col292.clone() * sum_bit_col304.clone()))))
                        + (((M31_4.clone() * sum_bit_col304.clone())
                            * sum_bit_col280.clone())
                            * sum_bit_col292.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col270.clone() + sum_bit_col281.clone())
                        + sum_bit_col293.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col270.clone() * sum_bit_col281.clone())
                                + (sum_bit_col281.clone() * sum_bit_col293.clone()))
                                + (sum_bit_col293.clone() * sum_bit_col270.clone()))))
                        + (((M31_4.clone() * sum_bit_col270.clone())
                            * sum_bit_col281.clone())
                            * sum_bit_col293.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col271.clone() + sum_bit_col282.clone())
                        + sum_bit_col294.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col271.clone() * sum_bit_col282.clone())
                                + (sum_bit_col282.clone() * sum_bit_col294.clone()))
                                + (sum_bit_col294.clone() * sum_bit_col271.clone()))))
                        + (((M31_4.clone() * sum_bit_col271.clone())
                            * sum_bit_col282.clone())
                            * sum_bit_col294.clone()))
                        * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col289.clone()
                    * sha256_bit_col56.clone())
                    + (sha256_bit_col56.clone() * sha256_bit_col88.clone()))
                    + (sha256_bit_col88.clone() * sum_bit_col289.clone()))
                    - (((M31_2.clone() * sum_bit_col289.clone())
                        * sha256_bit_col56.clone())
                        * sha256_bit_col88.clone()))
                    + (((((sum_bit_col290.clone()
                        * sha256_bit_col57.clone())
                        + (sha256_bit_col57.clone()
                            * sha256_bit_col89.clone()))
                        + (sha256_bit_col89.clone() * sum_bit_col290.clone()))
                        - (((M31_2.clone() * sum_bit_col290.clone())
                            * sha256_bit_col57.clone())
                            * sha256_bit_col89.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col291.clone() * sha256_bit_col58.clone())
                        + (sha256_bit_col58.clone()
                            * sha256_bit_col90.clone()))
                        + (sha256_bit_col90.clone() * sum_bit_col291.clone()))
                        - (((M31_2.clone() * sum_bit_col291.clone())
                            * sha256_bit_col58.clone())
                            * sha256_bit_col90.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col292.clone() * sha256_bit_col59.clone())
                        + (sha256_bit_col59.clone()
                            * sha256_bit_col91.clone()))
                        + (sha256_bit_col91.clone() * sum_bit_col292.clone()))
                        - (((M31_2.clone() * sum_bit_col292.clone())
                            * sha256_bit_col59.clone())
                            * sha256_bit_col91.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col293.clone() * sha256_bit_col60.clone())
                        + (sha256_bit_col60.clone() * sha256_bit_col92.clone()))
                        + (sha256_bit_col92.clone() * sum_bit_col293.clone()))
                        - (((M31_2.clone() * sum_bit_col293.clone())
                            * sha256_bit_col60.clone())
                            * sha256_bit_col92.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col294.clone() * sha256_bit_col61.clone())
                        + (sha256_bit_col61.clone() * sha256_bit_col93.clone()))
                        + (sha256_bit_col93.clone() * sum_bit_col294.clone()))
                        - (((M31_2.clone() * sum_bit_col294.clone())
                            * sha256_bit_col61.clone())
                            * sha256_bit_col93.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col295.clone() * sha256_bit_col62.clone())
                        + (sha256_bit_col62.clone() * sha256_bit_col94.clone()))
                        + (sha256_bit_col94.clone() * sum_bit_col295.clone()))
                        - (((M31_2.clone() * sum_bit_col295.clone())
                            * sha256_bit_col62.clone())
                            * sha256_bit_col94.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col296.clone() * sha256_bit_col63.clone())
                        + (sha256_bit_col63.clone() * sha256_bit_col95.clone()))
                        + (sha256_bit_col95.clone() * sum_bit_col296.clone()))
                        - (((M31_2.clone() * sum_bit_col296.clone())
                            * sha256_bit_col63.clone())
                            * sha256_bit_col95.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col297.clone() * sha256_bit_col64.clone())
                        + (sha256_bit_col64.clone() * sha256_bit_col96.clone()))
                        + (sha256_bit_col96.clone() * sum_bit_col297.clone()))
                        - (((M31_2.clone() * sum_bit_col297.clone())
                            * sha256_bit_col64.clone())
                            * sha256_bit_col96.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col298.clone() * sha256_bit_col65.clone())
                        + (sha256_bit_col65.clone() * sha256_bit_col97.clone()))
                        + (sha256_bit_col97.clone() * sum_bit_col298.clone()))
                        - (((M31_2.clone() * sum_bit_col298.clone())
                            * sha256_bit_col65.clone())
                            * sha256_bit_col97.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col299.clone() * sha256_bit_col66.clone())
                        + (sha256_bit_col66.clone() * sha256_bit_col98.clone()))
                        + (sha256_bit_col98.clone() * sum_bit_col299.clone()))
                        - (((M31_2.clone() * sum_bit_col299.clone())
                            * sha256_bit_col66.clone())
                            * sha256_bit_col98.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col300.clone() * sha256_bit_col67.clone())
                        + (sha256_bit_col67.clone() * sha256_bit_col99.clone()))
                        + (sha256_bit_col99.clone() * sum_bit_col300.clone()))
                        - (((M31_2.clone() * sum_bit_col300.clone())
                            * sha256_bit_col67.clone())
                            * sha256_bit_col99.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col301.clone() * sha256_bit_col68.clone())
                        + (sha256_bit_col68.clone() * sha256_bit_col100.clone()))
                        + (sha256_bit_col100.clone() * sum_bit_col301.clone()))
                        - (((M31_2.clone() * sum_bit_col301.clone())
                            * sha256_bit_col68.clone())
                            * sha256_bit_col100.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col302.clone() * sha256_bit_col69.clone())
                        + (sha256_bit_col69.clone() * sha256_bit_col101.clone()))
                        + (sha256_bit_col101.clone() * sum_bit_col302.clone()))
                        - (((M31_2.clone() * sum_bit_col302.clone())
                            * sha256_bit_col69.clone())
                            * sha256_bit_col101.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col303.clone() * sha256_bit_col70.clone())
                        + (sha256_bit_col70.clone() * sha256_bit_col102.clone()))
                        + (sha256_bit_col102.clone() * sum_bit_col303.clone()))
                        - (((M31_2.clone() * sum_bit_col303.clone())
                            * sha256_bit_col70.clone())
                            * sha256_bit_col102.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col304.clone() * sha256_bit_col71.clone())
                        + (sha256_bit_col71.clone() * sha256_bit_col103.clone()))
                        + (sha256_bit_col103.clone() * sum_bit_col304.clone()))
                        - (((M31_2.clone() * sum_bit_col304.clone())
                            * sha256_bit_col71.clone())
                            * sha256_bit_col103.clone()))
                        * M31_32768.clone())))
                + ((carry_lo_bit_col362.clone()
                    + (carry_lo_bit_col363.clone() * M31_2.clone()))
                    + (carry_lo_bit_col364.clone() * M31_4.clone())))
                - (((((((((((((((sum_bit_col365.clone()
                    + (sum_bit_col366.clone() * M31_2.clone()))
                    + (sum_bit_col367.clone() * M31_4.clone()))
                    + (sum_bit_col368.clone() * M31_8.clone()))
                    + (sum_bit_col369.clone() * M31_16.clone()))
                    + (sum_bit_col370.clone() * M31_32.clone()))
                    + (sum_bit_col371.clone() * M31_64.clone()))
                    + (sum_bit_col372.clone() * M31_128.clone()))
                    + (sum_bit_col373.clone() * M31_256.clone()))
                    + (sum_bit_col374.clone() * M31_512.clone()))
                    + (sum_bit_col375.clone() * M31_1024.clone()))
                    + (sum_bit_col376.clone() * M31_2048.clone()))
                    + (sum_bit_col377.clone() * M31_4096.clone()))
                    + (sum_bit_col378.clone() * M31_8192.clone()))
                    + (sum_bit_col379.clone() * M31_16384.clone()))
                    + (sum_bit_col380.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_hi_bit_col381.clone()
                        + (carry_hi_bit_col382.clone() * M31_2.clone()))
                        + (carry_hi_bit_col383.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col384.clone() * (sum_bit_col384.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col385.clone() * (sum_bit_col385.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col386.clone() * (sum_bit_col386.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col387.clone() * (sum_bit_col387.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col388.clone() * (sum_bit_col388.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col389.clone() * (sum_bit_col389.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col390.clone() * (sum_bit_col390.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col391.clone() * (sum_bit_col391.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col392.clone() * (sum_bit_col392.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col393.clone() * (sum_bit_col393.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col394.clone() * (sum_bit_col394.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col395.clone() * (sum_bit_col395.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col396.clone() * (sum_bit_col396.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col397.clone() * (sum_bit_col397.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col398.clone() * (sum_bit_col398.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col399.clone() * (sum_bit_col399.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col400.clone() * (carry_lo_bit_col400.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col401.clone() * (carry_lo_bit_col401.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col402.clone() * (carry_lo_bit_col402.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            ((((((((((((((((((((((sha256_bit_col72.clone()
                + (sha256_bit_col73.clone() * M31_2.clone()))
                + (sha256_bit_col74.clone() * M31_4.clone()))
                + (sha256_bit_col75.clone() * M31_8.clone()))
                + (sha256_bit_col76.clone() * M31_16.clone()))
                + (sha256_bit_col77.clone() * M31_32.clone()))
                + (sha256_bit_col78.clone() * M31_64.clone()))
                + (sha256_bit_col79.clone() * M31_128.clone()))
                + (sha256_bit_col80.clone() * M31_256.clone()))
                + (sha256_bit_col81.clone() * M31_512.clone()))
                + (sha256_bit_col82.clone() * M31_1024.clone()))
                + (sha256_bit_col83.clone() * M31_2048.clone()))
                + (sha256_bit_col84.clone() * M31_4096.clone()))
                + (sha256_bit_col85.clone() * M31_8192.clone()))
                + (sha256_bit_col86.clone() * M31_16384.clone()))
                + (sha256_bit_col87.clone() * M31_32768.clone()))
                + (((((((((((((((sha256_bit_col168.clone()
                    + (sha256_bit_col169.clone() * M31_2.clone()))
                    + (sha256_bit_col170.clone() * M31_4.clone()))
                    + (sha256_bit_col171.clone() * M31_8.clone()))
                    + (sha256_bit_col172.clone() * M31_16.clone()))
                    + (sha256_bit_col173.clone() * M31_32.clone()))
                    + (sha256_bit_col174.clone() * M31_64.clone()))
                    + (sha256_bit_col175.clone() * M31_128.clone()))
                    + (sha256_bit_col176.clone() * M31_256.clone()))
                    + (sha256_bit_col177.clone() * M31_512.clone()))
                    + (sha256_bit_col178.clone() * M31_1024.clone()))
                    + (sha256_bit_col179.clone() * M31_2048.clone()))
                    + (sha256_bit_col180.clone() * M31_4096.clone()))
                    + (sha256_bit_col181.clone() * M31_8192.clone()))
                    + (sha256_bit_col182.clone() * M31_16384.clone()))
                    + (sha256_bit_col183.clone() * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col314.clone()
                    + sum_bit_col319.clone())
                    + sum_bit_col336.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col314.clone()
                            * sum_bit_col319.clone())
                            + (sum_bit_col319.clone()
                                * sum_bit_col336.clone()))
                            + (sum_bit_col336.clone()
                                * sum_bit_col314.clone()))))
                    + (((M31_4.clone() * sum_bit_col314.clone())
                        * sum_bit_col319.clone())
                        * sum_bit_col336.clone()))
                    + (((((sum_bit_col315.clone()
                        + sum_bit_col320.clone())
                        + sum_bit_col337.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col315.clone()
                                * sum_bit_col320.clone())
                                + (sum_bit_col320.clone()
                                    * sum_bit_col337.clone()))
                                + (sum_bit_col337.clone()
                                    * sum_bit_col315.clone()))))
                        + (((M31_4.clone() * sum_bit_col315.clone())
                            * sum_bit_col320.clone())
                            * sum_bit_col337.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col316.clone() + sum_bit_col321.clone())
                        + sum_bit_col338.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col316.clone()
                                * sum_bit_col321.clone())
                                + (sum_bit_col321.clone()
                                    * sum_bit_col338.clone()))
                                + (sum_bit_col338.clone()
                                    * sum_bit_col316.clone()))))
                        + (((M31_4.clone() * sum_bit_col316.clone())
                            * sum_bit_col321.clone())
                            * sum_bit_col338.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col317.clone() + sum_bit_col322.clone())
                        + sum_bit_col339.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col317.clone()
                                * sum_bit_col322.clone())
                                + (sum_bit_col322.clone()
                                    * sum_bit_col339.clone()))
                                + (sum_bit_col339.clone()
                                    * sum_bit_col317.clone()))))
                        + (((M31_4.clone() * sum_bit_col317.clone())
                            * sum_bit_col322.clone())
                            * sum_bit_col339.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col318.clone() + sum_bit_col323.clone())
                        + sum_bit_col340.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col318.clone()
                                * sum_bit_col323.clone())
                                + (sum_bit_col323.clone()
                                    * sum_bit_col340.clone()))
                                + (sum_bit_col340.clone()
                                    * sum_bit_col318.clone()))))
                        + (((M31_4.clone() * sum_bit_col318.clone())
                            * sum_bit_col323.clone())
                            * sum_bit_col340.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col319.clone() + sum_bit_col327.clone())
                        + sum_bit_col341.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col319.clone()
                                * sum_bit_col327.clone())
                                + (sum_bit_col327.clone()
                                    * sum_bit_col341.clone()))
                                + (sum_bit_col341.clone()
                                    * sum_bit_col319.clone()))))
                        + (((M31_4.clone() * sum_bit_col319.clone())
                            * sum_bit_col327.clone())
                            * sum_bit_col341.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col320.clone() + sum_bit_col328.clone())
                        + sum_bit_col342.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col320.clone()
                                * sum_bit_col328.clone())
                                + (sum_bit_col328.clone()
                                    * sum_bit_col342.clone()))
                                + (sum_bit_col342.clone()
                                    * sum_bit_col320.clone()))))
                        + (((M31_4.clone() * sum_bit_col320.clone())
                            * sum_bit_col328.clone())
                            * sum_bit_col342.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col321.clone() + sum_bit_col329.clone())
                        + sum_bit_col308.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col321.clone()
                                * sum_bit_col329.clone())
                                + (sum_bit_col329.clone()
                                    * sum_bit_col308.clone()))
                                + (sum_bit_col308.clone()
                                    * sum_bit_col321.clone()))))
                        + (((M31_4.clone() * sum_bit_col321.clone())
                            * sum_bit_col329.clone())
                            * sum_bit_col308.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col322.clone() + sum_bit_col330.clone())
                        + sum_bit_col309.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col322.clone()
                                * sum_bit_col330.clone())
                                + (sum_bit_col330.clone()
                                    * sum_bit_col309.clone()))
                                + (sum_bit_col309.clone()
                                    * sum_bit_col322.clone()))))
                        + (((M31_4.clone() * sum_bit_col322.clone())
                            * sum_bit_col330.clone())
                            * sum_bit_col309.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col323.clone() + sum_bit_col331.clone())
                        + sum_bit_col310.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col323.clone()
                                * sum_bit_col331.clone())
                                + (sum_bit_col331.clone()
                                    * sum_bit_col310.clone()))
                                + (sum_bit_col310.clone()
                                    * sum_bit_col323.clone()))))
                        + (((M31_4.clone() * sum_bit_col323.clone())
                            * sum_bit_col331.clone())
                            * sum_bit_col310.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col327.clone() + sum_bit_col332.clone())
                        + sum_bit_col311.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col327.clone() * sum_bit_col332.clone())
                                + (sum_bit_col332.clone()
                                    * sum_bit_col311.clone()))
                                + (sum_bit_col311.clone()
                                    * sum_bit_col327.clone()))))
                        + (((M31_4.clone() * sum_bit_col327.clone())
                            * sum_bit_col332.clone())
                            * sum_bit_col311.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col328.clone() + sum_bit_col333.clone())
                        + sum_bit_col312.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col328.clone() * sum_bit_col333.clone())
                                + (sum_bit_col333.clone()
                                    * sum_bit_col312.clone()))
                                + (sum_bit_col312.clone() * sum_bit_col328.clone()))))
                        + (((M31_4.clone() * sum_bit_col328.clone())
                            * sum_bit_col333.clone())
                            * sum_bit_col312.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col329.clone() + sum_bit_col334.clone())
                        + sum_bit_col313.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col329.clone() * sum_bit_col334.clone())
                                + (sum_bit_col334.clone() * sum_bit_col313.clone()))
                                + (sum_bit_col313.clone() * sum_bit_col329.clone()))))
                        + (((M31_4.clone() * sum_bit_col329.clone())
                            * sum_bit_col334.clone())
                            * sum_bit_col313.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col330.clone() + sum_bit_col335.clone())
                        + sum_bit_col314.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col330.clone() * sum_bit_col335.clone())
                                + (sum_bit_col335.clone() * sum_bit_col314.clone()))
                                + (sum_bit_col314.clone() * sum_bit_col330.clone()))))
                        + (((M31_4.clone() * sum_bit_col330.clone())
                            * sum_bit_col335.clone())
                            * sum_bit_col314.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col331.clone() + sum_bit_col336.clone())
                        + sum_bit_col315.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col331.clone() * sum_bit_col336.clone())
                                + (sum_bit_col336.clone() * sum_bit_col315.clone()))
                                + (sum_bit_col315.clone() * sum_bit_col331.clone()))))
                        + (((M31_4.clone() * sum_bit_col331.clone())
                            * sum_bit_col336.clone())
                            * sum_bit_col315.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col332.clone() + sum_bit_col337.clone())
                        + sum_bit_col316.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col332.clone() * sum_bit_col337.clone())
                                + (sum_bit_col337.clone() * sum_bit_col316.clone()))
                                + (sum_bit_col316.clone() * sum_bit_col332.clone()))))
                        + (((M31_4.clone() * sum_bit_col332.clone())
                            * sum_bit_col337.clone())
                            * sum_bit_col316.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col136.clone()
                    + (sum_bit_col308.clone()
                        * (sum_bit_col232.clone()
                            - sha256_bit_col136.clone())))
                    + ((sha256_bit_col137.clone()
                        + (sum_bit_col309.clone()
                            * (sum_bit_col233.clone()
                                - sha256_bit_col137.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col138.clone()
                        + (sum_bit_col310.clone()
                            * (sum_bit_col234.clone()
                                - sha256_bit_col138.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col139.clone()
                        + (sum_bit_col311.clone()
                            * (sum_bit_col235.clone()
                                - sha256_bit_col139.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col140.clone()
                        + (sum_bit_col312.clone()
                            * (sum_bit_col236.clone()
                                - sha256_bit_col140.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col141.clone()
                        + (sum_bit_col313.clone()
                            * (sum_bit_col237.clone()
                                - sha256_bit_col141.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col142.clone()
                        + (sum_bit_col314.clone()
                            * (sum_bit_col238.clone()
                                - sha256_bit_col142.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col143.clone()
                        + (sum_bit_col315.clone()
                            * (sum_bit_col239.clone() - sha256_bit_col143.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col144.clone()
                        + (sum_bit_col316.clone()
                            * (sum_bit_col240.clone() - sha256_bit_col144.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col145.clone()
                        + (sum_bit_col317.clone()
                            * (sum_bit_col241.clone() - sha256_bit_col145.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col146.clone()
                        + (sum_bit_col318.clone()
                            * (sum_bit_col242.clone() - sha256_bit_col146.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col147.clone()
                        + (sum_bit_col319.clone()
                            * (sum_bit_col243.clone() - sha256_bit_col147.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col148.clone()
                        + (sum_bit_col320.clone()
                            * (sum_bit_col244.clone() - sha256_bit_col148.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col149.clone()
                        + (sum_bit_col321.clone()
                            * (sum_bit_col245.clone() - sha256_bit_col149.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col150.clone()
                        + (sum_bit_col322.clone()
                            * (sum_bit_col246.clone() - sha256_bit_col150.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col151.clone()
                        + (sum_bit_col323.clone()
                            * (sum_bit_col247.clone() - sha256_bit_col151.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_lo_2.clone())
                + input_w_2_limb_0_col20.clone())
                - (((((((((((((((sum_bit_col384.clone()
                    + (sum_bit_col385.clone() * M31_2.clone()))
                    + (sum_bit_col386.clone() * M31_4.clone()))
                    + (sum_bit_col387.clone() * M31_8.clone()))
                    + (sum_bit_col388.clone() * M31_16.clone()))
                    + (sum_bit_col389.clone() * M31_32.clone()))
                    + (sum_bit_col390.clone() * M31_64.clone()))
                    + (sum_bit_col391.clone() * M31_128.clone()))
                    + (sum_bit_col392.clone() * M31_256.clone()))
                    + (sum_bit_col393.clone() * M31_512.clone()))
                    + (sum_bit_col394.clone() * M31_1024.clone()))
                    + (sum_bit_col395.clone() * M31_2048.clone()))
                    + (sum_bit_col396.clone() * M31_4096.clone()))
                    + (sum_bit_col397.clone() * M31_8192.clone()))
                    + (sum_bit_col398.clone() * M31_16384.clone()))
                    + (sum_bit_col399.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_lo_bit_col400.clone()
                        + (carry_lo_bit_col401.clone() * M31_2.clone()))
                        + (carry_lo_bit_col402.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col403.clone() * (sum_bit_col403.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col404.clone() * (sum_bit_col404.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col405.clone() * (sum_bit_col405.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col406.clone() * (sum_bit_col406.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col407.clone() * (sum_bit_col407.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col408.clone() * (sum_bit_col408.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col409.clone() * (sum_bit_col409.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col410.clone() * (sum_bit_col410.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col411.clone() * (sum_bit_col411.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col412.clone() * (sum_bit_col412.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col413.clone() * (sum_bit_col413.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col414.clone() * (sum_bit_col414.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col415.clone() * (sum_bit_col415.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col416.clone() * (sum_bit_col416.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col417.clone() * (sum_bit_col417.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col418.clone() * (sum_bit_col418.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col419.clone() * (carry_hi_bit_col419.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col420.clone() * (carry_hi_bit_col420.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col421.clone() * (carry_hi_bit_col421.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            (((((((((((((((((((((((sha256_bit_col88.clone()
                + (sha256_bit_col89.clone() * M31_2.clone()))
                + (sha256_bit_col90.clone() * M31_4.clone()))
                + (sha256_bit_col91.clone() * M31_8.clone()))
                + (sha256_bit_col92.clone() * M31_16.clone()))
                + (sha256_bit_col93.clone() * M31_32.clone()))
                + (sha256_bit_col94.clone() * M31_64.clone()))
                + (sha256_bit_col95.clone() * M31_128.clone()))
                + (sha256_bit_col96.clone() * M31_256.clone()))
                + (sha256_bit_col97.clone() * M31_512.clone()))
                + (sha256_bit_col98.clone() * M31_1024.clone()))
                + (sha256_bit_col99.clone() * M31_2048.clone()))
                + (sha256_bit_col100.clone() * M31_4096.clone()))
                + (sha256_bit_col101.clone() * M31_8192.clone()))
                + (sha256_bit_col102.clone() * M31_16384.clone()))
                + (sha256_bit_col103.clone() * M31_32768.clone()))
                + (((((((((((((((sha256_bit_col184.clone()
                    + (sha256_bit_col185.clone() * M31_2.clone()))
                    + (sha256_bit_col186.clone() * M31_4.clone()))
                    + (sha256_bit_col187.clone() * M31_8.clone()))
                    + (sha256_bit_col188.clone() * M31_16.clone()))
                    + (sha256_bit_col189.clone() * M31_32.clone()))
                    + (sha256_bit_col190.clone() * M31_64.clone()))
                    + (sha256_bit_col191.clone() * M31_128.clone()))
                    + (sha256_bit_col192.clone() * M31_256.clone()))
                    + (sha256_bit_col193.clone() * M31_512.clone()))
                    + (sha256_bit_col194.clone() * M31_1024.clone()))
                    + (sha256_bit_col195.clone() * M31_2048.clone()))
                    + (sha256_bit_col196.clone() * M31_4096.clone()))
                    + (sha256_bit_col197.clone() * M31_8192.clone()))
                    + (sha256_bit_col198.clone() * M31_16384.clone()))
                    + (sha256_bit_col199.clone() * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col333.clone()
                    + sum_bit_col338.clone())
                    + sum_bit_col317.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col333.clone()
                            * sum_bit_col338.clone())
                            + (sum_bit_col338.clone()
                                * sum_bit_col317.clone()))
                            + (sum_bit_col317.clone()
                                * sum_bit_col333.clone()))))
                    + (((M31_4.clone() * sum_bit_col333.clone())
                        * sum_bit_col338.clone())
                        * sum_bit_col317.clone()))
                    + (((((sum_bit_col334.clone()
                        + sum_bit_col339.clone())
                        + sum_bit_col318.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col334.clone()
                                * sum_bit_col339.clone())
                                + (sum_bit_col339.clone()
                                    * sum_bit_col318.clone()))
                                + (sum_bit_col318.clone()
                                    * sum_bit_col334.clone()))))
                        + (((M31_4.clone() * sum_bit_col334.clone())
                            * sum_bit_col339.clone())
                            * sum_bit_col318.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col335.clone()
                        + sum_bit_col340.clone())
                        + sum_bit_col319.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col335.clone()
                                * sum_bit_col340.clone())
                                + (sum_bit_col340.clone()
                                    * sum_bit_col319.clone()))
                                + (sum_bit_col319.clone()
                                    * sum_bit_col335.clone()))))
                        + (((M31_4.clone() * sum_bit_col335.clone())
                            * sum_bit_col340.clone())
                            * sum_bit_col319.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col336.clone() + sum_bit_col341.clone())
                        + sum_bit_col320.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col336.clone()
                                * sum_bit_col341.clone())
                                + (sum_bit_col341.clone()
                                    * sum_bit_col320.clone()))
                                + (sum_bit_col320.clone()
                                    * sum_bit_col336.clone()))))
                        + (((M31_4.clone() * sum_bit_col336.clone())
                            * sum_bit_col341.clone())
                            * sum_bit_col320.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col337.clone() + sum_bit_col342.clone())
                        + sum_bit_col321.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col337.clone()
                                * sum_bit_col342.clone())
                                + (sum_bit_col342.clone()
                                    * sum_bit_col321.clone()))
                                + (sum_bit_col321.clone()
                                    * sum_bit_col337.clone()))))
                        + (((M31_4.clone() * sum_bit_col337.clone())
                            * sum_bit_col342.clone())
                            * sum_bit_col321.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col338.clone() + sum_bit_col308.clone())
                        + sum_bit_col322.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col338.clone()
                                * sum_bit_col308.clone())
                                + (sum_bit_col308.clone()
                                    * sum_bit_col322.clone()))
                                + (sum_bit_col322.clone()
                                    * sum_bit_col338.clone()))))
                        + (((M31_4.clone() * sum_bit_col338.clone())
                            * sum_bit_col308.clone())
                            * sum_bit_col322.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col339.clone() + sum_bit_col309.clone())
                        + sum_bit_col323.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col339.clone()
                                * sum_bit_col309.clone())
                                + (sum_bit_col309.clone()
                                    * sum_bit_col323.clone()))
                                + (sum_bit_col323.clone()
                                    * sum_bit_col339.clone()))))
                        + (((M31_4.clone() * sum_bit_col339.clone())
                            * sum_bit_col309.clone())
                            * sum_bit_col323.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col340.clone() + sum_bit_col310.clone())
                        + sum_bit_col327.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col340.clone()
                                * sum_bit_col310.clone())
                                + (sum_bit_col310.clone()
                                    * sum_bit_col327.clone()))
                                + (sum_bit_col327.clone()
                                    * sum_bit_col340.clone()))))
                        + (((M31_4.clone() * sum_bit_col340.clone())
                            * sum_bit_col310.clone())
                            * sum_bit_col327.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col341.clone() + sum_bit_col311.clone())
                        + sum_bit_col328.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col341.clone()
                                * sum_bit_col311.clone())
                                + (sum_bit_col311.clone()
                                    * sum_bit_col328.clone()))
                                + (sum_bit_col328.clone()
                                    * sum_bit_col341.clone()))))
                        + (((M31_4.clone() * sum_bit_col341.clone())
                            * sum_bit_col311.clone())
                            * sum_bit_col328.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col342.clone() + sum_bit_col312.clone())
                        + sum_bit_col329.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col342.clone()
                                * sum_bit_col312.clone())
                                + (sum_bit_col312.clone()
                                    * sum_bit_col329.clone()))
                                + (sum_bit_col329.clone()
                                    * sum_bit_col342.clone()))))
                        + (((M31_4.clone() * sum_bit_col342.clone())
                            * sum_bit_col312.clone())
                            * sum_bit_col329.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col308.clone() + sum_bit_col313.clone())
                        + sum_bit_col330.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col308.clone()
                                * sum_bit_col313.clone())
                                + (sum_bit_col313.clone()
                                    * sum_bit_col330.clone()))
                                + (sum_bit_col330.clone()
                                    * sum_bit_col308.clone()))))
                        + (((M31_4.clone() * sum_bit_col308.clone())
                            * sum_bit_col313.clone())
                            * sum_bit_col330.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col309.clone() + sum_bit_col314.clone())
                        + sum_bit_col331.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col309.clone() * sum_bit_col314.clone())
                                + (sum_bit_col314.clone()
                                    * sum_bit_col331.clone()))
                                + (sum_bit_col331.clone()
                                    * sum_bit_col309.clone()))))
                        + (((M31_4.clone() * sum_bit_col309.clone())
                            * sum_bit_col314.clone())
                            * sum_bit_col331.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col310.clone() + sum_bit_col315.clone())
                        + sum_bit_col332.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col310.clone() * sum_bit_col315.clone())
                                + (sum_bit_col315.clone()
                                    * sum_bit_col332.clone()))
                                + (sum_bit_col332.clone() * sum_bit_col310.clone()))))
                        + (((M31_4.clone() * sum_bit_col310.clone())
                            * sum_bit_col315.clone())
                            * sum_bit_col332.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col311.clone() + sum_bit_col316.clone())
                        + sum_bit_col333.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col311.clone() * sum_bit_col316.clone())
                                + (sum_bit_col316.clone() * sum_bit_col333.clone()))
                                + (sum_bit_col333.clone() * sum_bit_col311.clone()))))
                        + (((M31_4.clone() * sum_bit_col311.clone())
                            * sum_bit_col316.clone())
                            * sum_bit_col333.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col312.clone() + sum_bit_col317.clone())
                        + sum_bit_col334.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col312.clone() * sum_bit_col317.clone())
                                + (sum_bit_col317.clone() * sum_bit_col334.clone()))
                                + (sum_bit_col334.clone() * sum_bit_col312.clone()))))
                        + (((M31_4.clone() * sum_bit_col312.clone())
                            * sum_bit_col317.clone())
                            * sum_bit_col334.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col313.clone() + sum_bit_col318.clone())
                        + sum_bit_col335.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col313.clone() * sum_bit_col318.clone())
                                + (sum_bit_col318.clone() * sum_bit_col335.clone()))
                                + (sum_bit_col335.clone() * sum_bit_col313.clone()))))
                        + (((M31_4.clone() * sum_bit_col313.clone())
                            * sum_bit_col318.clone())
                            * sum_bit_col335.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col152.clone()
                    + (sum_bit_col327.clone()
                        * (sum_bit_col251.clone()
                            - sha256_bit_col152.clone())))
                    + ((sha256_bit_col153.clone()
                        + (sum_bit_col328.clone()
                            * (sum_bit_col252.clone()
                                - sha256_bit_col153.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col154.clone()
                        + (sum_bit_col329.clone()
                            * (sum_bit_col253.clone()
                                - sha256_bit_col154.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col155.clone()
                        + (sum_bit_col330.clone()
                            * (sum_bit_col254.clone()
                                - sha256_bit_col155.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col156.clone()
                        + (sum_bit_col331.clone()
                            * (sum_bit_col255.clone()
                                - sha256_bit_col156.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col157.clone()
                        + (sum_bit_col332.clone()
                            * (sum_bit_col256.clone()
                                - sha256_bit_col157.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col158.clone()
                        + (sum_bit_col333.clone()
                            * (sum_bit_col257.clone()
                                - sha256_bit_col158.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col159.clone()
                        + (sum_bit_col334.clone()
                            * (sum_bit_col258.clone()
                                - sha256_bit_col159.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col160.clone()
                        + (sum_bit_col335.clone()
                            * (sum_bit_col259.clone() - sha256_bit_col160.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col161.clone()
                        + (sum_bit_col336.clone()
                            * (sum_bit_col260.clone() - sha256_bit_col161.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col162.clone()
                        + (sum_bit_col337.clone()
                            * (sum_bit_col261.clone() - sha256_bit_col162.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col163.clone()
                        + (sum_bit_col338.clone()
                            * (sum_bit_col262.clone() - sha256_bit_col163.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col164.clone()
                        + (sum_bit_col339.clone()
                            * (sum_bit_col263.clone() - sha256_bit_col164.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col165.clone()
                        + (sum_bit_col340.clone()
                            * (sum_bit_col264.clone() - sha256_bit_col165.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col166.clone()
                        + (sum_bit_col341.clone()
                            * (sum_bit_col265.clone() - sha256_bit_col166.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col167.clone()
                        + (sum_bit_col342.clone()
                            * (sum_bit_col266.clone() - sha256_bit_col167.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_hi_2.clone())
                + input_w_2_limb_1_col21.clone())
                + ((carry_lo_bit_col400.clone()
                    + (carry_lo_bit_col401.clone() * M31_2.clone()))
                    + (carry_lo_bit_col402.clone() * M31_4.clone())))
                - (((((((((((((((sum_bit_col403.clone()
                    + (sum_bit_col404.clone() * M31_2.clone()))
                    + (sum_bit_col405.clone() * M31_4.clone()))
                    + (sum_bit_col406.clone() * M31_8.clone()))
                    + (sum_bit_col407.clone() * M31_16.clone()))
                    + (sum_bit_col408.clone() * M31_32.clone()))
                    + (sum_bit_col409.clone() * M31_64.clone()))
                    + (sum_bit_col410.clone() * M31_128.clone()))
                    + (sum_bit_col411.clone() * M31_256.clone()))
                    + (sum_bit_col412.clone() * M31_512.clone()))
                    + (sum_bit_col413.clone() * M31_1024.clone()))
                    + (sum_bit_col414.clone() * M31_2048.clone()))
                    + (sum_bit_col415.clone() * M31_4096.clone()))
                    + (sum_bit_col416.clone() * M31_8192.clone()))
                    + (sum_bit_col417.clone() * M31_16384.clone()))
                    + (sum_bit_col418.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_hi_bit_col419.clone()
                        + (carry_hi_bit_col420.clone() * M31_2.clone()))
                        + (carry_hi_bit_col421.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col422.clone() * (sum_bit_col422.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col423.clone() * (sum_bit_col423.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col424.clone() * (sum_bit_col424.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col425.clone() * (sum_bit_col425.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col426.clone() * (sum_bit_col426.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col427.clone() * (sum_bit_col427.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col428.clone() * (sum_bit_col428.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col429.clone() * (sum_bit_col429.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col430.clone() * (sum_bit_col430.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col431.clone() * (sum_bit_col431.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col432.clone() * (sum_bit_col432.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col433.clone() * (sum_bit_col433.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col434.clone() * (sum_bit_col434.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col435.clone() * (sum_bit_col435.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col436.clone() * (sum_bit_col436.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col437.clone() * (sum_bit_col437.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col438.clone() * (carry_lo_bit_col438.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col439.clone() * (carry_lo_bit_col439.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col440.clone() * (carry_lo_bit_col440.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            (((((((((((((((((((((((sha256_bit_col168.clone()
                + (sha256_bit_col169.clone() * M31_2.clone()))
                + (sha256_bit_col170.clone() * M31_4.clone()))
                + (sha256_bit_col171.clone() * M31_8.clone()))
                + (sha256_bit_col172.clone() * M31_16.clone()))
                + (sha256_bit_col173.clone() * M31_32.clone()))
                + (sha256_bit_col174.clone() * M31_64.clone()))
                + (sha256_bit_col175.clone() * M31_128.clone()))
                + (sha256_bit_col176.clone() * M31_256.clone()))
                + (sha256_bit_col177.clone() * M31_512.clone()))
                + (sha256_bit_col178.clone() * M31_1024.clone()))
                + (sha256_bit_col179.clone() * M31_2048.clone()))
                + (sha256_bit_col180.clone() * M31_4096.clone()))
                + (sha256_bit_col181.clone() * M31_8192.clone()))
                + (sha256_bit_col182.clone() * M31_16384.clone()))
                + (sha256_bit_col183.clone() * M31_32768.clone()))
                + (((((((((((((((((((sum_bit_col314.clone()
                    + sum_bit_col319.clone())
                    + sum_bit_col336.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col314.clone()
                            * sum_bit_col319.clone())
                            + (sum_bit_col319.clone()
                                * sum_bit_col336.clone()))
                            + (sum_bit_col336.clone()
                                * sum_bit_col314.clone()))))
                    + (((M31_4.clone() * sum_bit_col314.clone())
                        * sum_bit_col319.clone())
                        * sum_bit_col336.clone()))
                    + (((((sum_bit_col315.clone()
                        + sum_bit_col320.clone())
                        + sum_bit_col337.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col315.clone()
                                * sum_bit_col320.clone())
                                + (sum_bit_col320.clone()
                                    * sum_bit_col337.clone()))
                                + (sum_bit_col337.clone()
                                    * sum_bit_col315.clone()))))
                        + (((M31_4.clone() * sum_bit_col315.clone())
                            * sum_bit_col320.clone())
                            * sum_bit_col337.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col316.clone()
                        + sum_bit_col321.clone())
                        + sum_bit_col338.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col316.clone()
                                * sum_bit_col321.clone())
                                + (sum_bit_col321.clone()
                                    * sum_bit_col338.clone()))
                                + (sum_bit_col338.clone()
                                    * sum_bit_col316.clone()))))
                        + (((M31_4.clone() * sum_bit_col316.clone())
                            * sum_bit_col321.clone())
                            * sum_bit_col338.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col317.clone()
                        + sum_bit_col322.clone())
                        + sum_bit_col339.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col317.clone()
                                * sum_bit_col322.clone())
                                + (sum_bit_col322.clone()
                                    * sum_bit_col339.clone()))
                                + (sum_bit_col339.clone()
                                    * sum_bit_col317.clone()))))
                        + (((M31_4.clone() * sum_bit_col317.clone())
                            * sum_bit_col322.clone())
                            * sum_bit_col339.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col318.clone() + sum_bit_col323.clone())
                        + sum_bit_col340.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col318.clone()
                                * sum_bit_col323.clone())
                                + (sum_bit_col323.clone()
                                    * sum_bit_col340.clone()))
                                + (sum_bit_col340.clone()
                                    * sum_bit_col318.clone()))))
                        + (((M31_4.clone() * sum_bit_col318.clone())
                            * sum_bit_col323.clone())
                            * sum_bit_col340.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col319.clone() + sum_bit_col327.clone())
                        + sum_bit_col341.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col319.clone()
                                * sum_bit_col327.clone())
                                + (sum_bit_col327.clone()
                                    * sum_bit_col341.clone()))
                                + (sum_bit_col341.clone()
                                    * sum_bit_col319.clone()))))
                        + (((M31_4.clone() * sum_bit_col319.clone())
                            * sum_bit_col327.clone())
                            * sum_bit_col341.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col320.clone() + sum_bit_col328.clone())
                        + sum_bit_col342.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col320.clone()
                                * sum_bit_col328.clone())
                                + (sum_bit_col328.clone()
                                    * sum_bit_col342.clone()))
                                + (sum_bit_col342.clone()
                                    * sum_bit_col320.clone()))))
                        + (((M31_4.clone() * sum_bit_col320.clone())
                            * sum_bit_col328.clone())
                            * sum_bit_col342.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col321.clone() + sum_bit_col329.clone())
                        + sum_bit_col308.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col321.clone()
                                * sum_bit_col329.clone())
                                + (sum_bit_col329.clone()
                                    * sum_bit_col308.clone()))
                                + (sum_bit_col308.clone()
                                    * sum_bit_col321.clone()))))
                        + (((M31_4.clone() * sum_bit_col321.clone())
                            * sum_bit_col329.clone())
                            * sum_bit_col308.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col322.clone() + sum_bit_col330.clone())
                        + sum_bit_col309.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col322.clone()
                                * sum_bit_col330.clone())
                                + (sum_bit_col330.clone()
                                    * sum_bit_col309.clone()))
                                + (sum_bit_col309.clone()
                                    * sum_bit_col322.clone()))))
                        + (((M31_4.clone() * sum_bit_col322.clone())
                            * sum_bit_col330.clone())
                            * sum_bit_col309.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col323.clone() + sum_bit_col331.clone())
                        + sum_bit_col310.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col323.clone()
                                * sum_bit_col331.clone())
                                + (sum_bit_col331.clone()
                                    * sum_bit_col310.clone()))
                                + (sum_bit_col310.clone()
                                    * sum_bit_col323.clone()))))
                        + (((M31_4.clone() * sum_bit_col323.clone())
                            * sum_bit_col331.clone())
                            * sum_bit_col310.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col327.clone() + sum_bit_col332.clone())
                        + sum_bit_col311.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col327.clone()
                                * sum_bit_col332.clone())
                                + (sum_bit_col332.clone()
                                    * sum_bit_col311.clone()))
                                + (sum_bit_col311.clone()
                                    * sum_bit_col327.clone()))))
                        + (((M31_4.clone() * sum_bit_col327.clone())
                            * sum_bit_col332.clone())
                            * sum_bit_col311.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col328.clone() + sum_bit_col333.clone())
                        + sum_bit_col312.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col328.clone()
                                * sum_bit_col333.clone())
                                + (sum_bit_col333.clone()
                                    * sum_bit_col312.clone()))
                                + (sum_bit_col312.clone()
                                    * sum_bit_col328.clone()))))
                        + (((M31_4.clone() * sum_bit_col328.clone())
                            * sum_bit_col333.clone())
                            * sum_bit_col312.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col329.clone() + sum_bit_col334.clone())
                        + sum_bit_col313.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col329.clone() * sum_bit_col334.clone())
                                + (sum_bit_col334.clone()
                                    * sum_bit_col313.clone()))
                                + (sum_bit_col313.clone()
                                    * sum_bit_col329.clone()))))
                        + (((M31_4.clone() * sum_bit_col329.clone())
                            * sum_bit_col334.clone())
                            * sum_bit_col313.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col330.clone() + sum_bit_col335.clone())
                        + sum_bit_col314.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col330.clone() * sum_bit_col335.clone())
                                + (sum_bit_col335.clone()
                                    * sum_bit_col314.clone()))
                                + (sum_bit_col314.clone() * sum_bit_col330.clone()))))
                        + (((M31_4.clone() * sum_bit_col330.clone())
                            * sum_bit_col335.clone())
                            * sum_bit_col314.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col331.clone() + sum_bit_col336.clone())
                        + sum_bit_col315.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col331.clone() * sum_bit_col336.clone())
                                + (sum_bit_col336.clone() * sum_bit_col315.clone()))
                                + (sum_bit_col315.clone() * sum_bit_col331.clone()))))
                        + (((M31_4.clone() * sum_bit_col331.clone())
                            * sum_bit_col336.clone())
                            * sum_bit_col315.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col332.clone() + sum_bit_col337.clone())
                        + sum_bit_col316.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col332.clone() * sum_bit_col337.clone())
                                + (sum_bit_col337.clone() * sum_bit_col316.clone()))
                                + (sum_bit_col316.clone() * sum_bit_col332.clone()))))
                        + (((M31_4.clone() * sum_bit_col332.clone())
                            * sum_bit_col337.clone())
                            * sum_bit_col316.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col136.clone()
                    + (sum_bit_col308.clone()
                        * (sum_bit_col232.clone()
                            - sha256_bit_col136.clone())))
                    + ((sha256_bit_col137.clone()
                        + (sum_bit_col309.clone()
                            * (sum_bit_col233.clone()
                                - sha256_bit_col137.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col138.clone()
                        + (sum_bit_col310.clone()
                            * (sum_bit_col234.clone()
                                - sha256_bit_col138.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col139.clone()
                        + (sum_bit_col311.clone()
                            * (sum_bit_col235.clone()
                                - sha256_bit_col139.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col140.clone()
                        + (sum_bit_col312.clone()
                            * (sum_bit_col236.clone()
                                - sha256_bit_col140.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col141.clone()
                        + (sum_bit_col313.clone()
                            * (sum_bit_col237.clone()
                                - sha256_bit_col141.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col142.clone()
                        + (sum_bit_col314.clone()
                            * (sum_bit_col238.clone()
                                - sha256_bit_col142.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col143.clone()
                        + (sum_bit_col315.clone()
                            * (sum_bit_col239.clone()
                                - sha256_bit_col143.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col144.clone()
                        + (sum_bit_col316.clone()
                            * (sum_bit_col240.clone()
                                - sha256_bit_col144.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col145.clone()
                        + (sum_bit_col317.clone()
                            * (sum_bit_col241.clone() - sha256_bit_col145.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col146.clone()
                        + (sum_bit_col318.clone()
                            * (sum_bit_col242.clone() - sha256_bit_col146.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col147.clone()
                        + (sum_bit_col319.clone()
                            * (sum_bit_col243.clone() - sha256_bit_col147.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col148.clone()
                        + (sum_bit_col320.clone()
                            * (sum_bit_col244.clone() - sha256_bit_col148.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col149.clone()
                        + (sum_bit_col321.clone()
                            * (sum_bit_col245.clone() - sha256_bit_col149.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col150.clone()
                        + (sum_bit_col322.clone()
                            * (sum_bit_col246.clone() - sha256_bit_col150.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col151.clone()
                        + (sum_bit_col323.clone()
                            * (sum_bit_col247.clone() - sha256_bit_col151.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_lo_2.clone())
                + input_w_2_limb_0_col20.clone())
                + (((((((((((((((((((sum_bit_col348.clone()
                    + sum_bit_col359.clone())
                    + sum_bit_col371.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col348.clone()
                            * sum_bit_col359.clone())
                            + (sum_bit_col359.clone()
                                * sum_bit_col371.clone()))
                            + (sum_bit_col371.clone()
                                * sum_bit_col348.clone()))))
                    + (((M31_4.clone() * sum_bit_col348.clone())
                        * sum_bit_col359.clone())
                        * sum_bit_col371.clone()))
                    + (((((sum_bit_col349.clone() + sum_bit_col360.clone())
                        + sum_bit_col372.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col349.clone()
                                * sum_bit_col360.clone())
                                + (sum_bit_col360.clone()
                                    * sum_bit_col372.clone()))
                                + (sum_bit_col372.clone()
                                    * sum_bit_col349.clone()))))
                        + (((M31_4.clone() * sum_bit_col349.clone())
                            * sum_bit_col360.clone())
                            * sum_bit_col372.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col350.clone() + sum_bit_col361.clone())
                        + sum_bit_col373.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col350.clone()
                                * sum_bit_col361.clone())
                                + (sum_bit_col361.clone()
                                    * sum_bit_col373.clone()))
                                + (sum_bit_col373.clone()
                                    * sum_bit_col350.clone()))))
                        + (((M31_4.clone() * sum_bit_col350.clone())
                            * sum_bit_col361.clone())
                            * sum_bit_col373.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col351.clone() + sum_bit_col365.clone())
                        + sum_bit_col374.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col351.clone()
                                * sum_bit_col365.clone())
                                + (sum_bit_col365.clone()
                                    * sum_bit_col374.clone()))
                                + (sum_bit_col374.clone()
                                    * sum_bit_col351.clone()))))
                        + (((M31_4.clone() * sum_bit_col351.clone())
                            * sum_bit_col365.clone())
                            * sum_bit_col374.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col352.clone() + sum_bit_col366.clone())
                        + sum_bit_col375.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col352.clone()
                                * sum_bit_col366.clone())
                                + (sum_bit_col366.clone()
                                    * sum_bit_col375.clone()))
                                + (sum_bit_col375.clone()
                                    * sum_bit_col352.clone()))))
                        + (((M31_4.clone() * sum_bit_col352.clone())
                            * sum_bit_col366.clone())
                            * sum_bit_col375.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col353.clone() + sum_bit_col367.clone())
                        + sum_bit_col376.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col353.clone()
                                * sum_bit_col367.clone())
                                + (sum_bit_col367.clone()
                                    * sum_bit_col376.clone()))
                                + (sum_bit_col376.clone()
                                    * sum_bit_col353.clone()))))
                        + (((M31_4.clone() * sum_bit_col353.clone())
                            * sum_bit_col367.clone())
                            * sum_bit_col376.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col354.clone() + sum_bit_col368.clone())
                        + sum_bit_col377.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col354.clone()
                                * sum_bit_col368.clone())
                                + (sum_bit_col368.clone()
                                    * sum_bit_col377.clone()))
                                + (sum_bit_col377.clone()
                                    * sum_bit_col354.clone()))))
                        + (((M31_4.clone() * sum_bit_col354.clone())
                            * sum_bit_col368.clone())
                            * sum_bit_col377.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col355.clone() + sum_bit_col369.clone())
                        + sum_bit_col378.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col355.clone()
                                * sum_bit_col369.clone())
                                + (sum_bit_col369.clone()
                                    * sum_bit_col378.clone()))
                                + (sum_bit_col378.clone()
                                    * sum_bit_col355.clone()))))
                        + (((M31_4.clone() * sum_bit_col355.clone())
                            * sum_bit_col369.clone())
                            * sum_bit_col378.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col356.clone() + sum_bit_col370.clone())
                        + sum_bit_col379.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col356.clone() * sum_bit_col370.clone())
                                + (sum_bit_col370.clone()
                                    * sum_bit_col379.clone()))
                                + (sum_bit_col379.clone()
                                    * sum_bit_col356.clone()))))
                        + (((M31_4.clone() * sum_bit_col356.clone())
                            * sum_bit_col370.clone())
                            * sum_bit_col379.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col357.clone() + sum_bit_col371.clone())
                        + sum_bit_col380.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col357.clone() * sum_bit_col371.clone())
                                + (sum_bit_col371.clone()
                                    * sum_bit_col380.clone()))
                                + (sum_bit_col380.clone() * sum_bit_col357.clone()))))
                        + (((M31_4.clone() * sum_bit_col357.clone())
                            * sum_bit_col371.clone())
                            * sum_bit_col380.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col358.clone() + sum_bit_col372.clone())
                        + sum_bit_col346.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col358.clone() * sum_bit_col372.clone())
                                + (sum_bit_col372.clone() * sum_bit_col346.clone()))
                                + (sum_bit_col346.clone() * sum_bit_col358.clone()))))
                        + (((M31_4.clone() * sum_bit_col358.clone())
                            * sum_bit_col372.clone())
                            * sum_bit_col346.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col359.clone() + sum_bit_col373.clone())
                        + sum_bit_col347.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col359.clone() * sum_bit_col373.clone())
                                + (sum_bit_col373.clone() * sum_bit_col347.clone()))
                                + (sum_bit_col347.clone() * sum_bit_col359.clone()))))
                        + (((M31_4.clone() * sum_bit_col359.clone())
                            * sum_bit_col373.clone())
                            * sum_bit_col347.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col360.clone() + sum_bit_col374.clone())
                        + sum_bit_col348.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col360.clone() * sum_bit_col374.clone())
                                + (sum_bit_col374.clone() * sum_bit_col348.clone()))
                                + (sum_bit_col348.clone() * sum_bit_col360.clone()))))
                        + (((M31_4.clone() * sum_bit_col360.clone())
                            * sum_bit_col374.clone())
                            * sum_bit_col348.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col361.clone() + sum_bit_col375.clone())
                        + sum_bit_col349.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col361.clone() * sum_bit_col375.clone())
                                + (sum_bit_col375.clone() * sum_bit_col349.clone()))
                                + (sum_bit_col349.clone() * sum_bit_col361.clone()))))
                        + (((M31_4.clone() * sum_bit_col361.clone())
                            * sum_bit_col375.clone())
                            * sum_bit_col349.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col365.clone() + sum_bit_col376.clone())
                        + sum_bit_col350.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col365.clone() * sum_bit_col376.clone())
                                + (sum_bit_col376.clone() * sum_bit_col350.clone()))
                                + (sum_bit_col350.clone() * sum_bit_col365.clone()))))
                        + (((M31_4.clone() * sum_bit_col365.clone())
                            * sum_bit_col376.clone())
                            * sum_bit_col350.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col366.clone() + sum_bit_col377.clone())
                        + sum_bit_col351.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col366.clone() * sum_bit_col377.clone())
                                + (sum_bit_col377.clone() * sum_bit_col351.clone()))
                                + (sum_bit_col351.clone() * sum_bit_col366.clone()))))
                        + (((M31_4.clone() * sum_bit_col366.clone())
                            * sum_bit_col377.clone())
                            * sum_bit_col351.clone()))
                        * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col346.clone()
                    * sum_bit_col270.clone())
                    + (sum_bit_col270.clone() * sha256_bit_col40.clone()))
                    + (sha256_bit_col40.clone() * sum_bit_col346.clone()))
                    - (((M31_2.clone() * sum_bit_col346.clone())
                        * sum_bit_col270.clone())
                        * sha256_bit_col40.clone()))
                    + (((((sum_bit_col347.clone() * sum_bit_col271.clone())
                        + (sum_bit_col271.clone() * sha256_bit_col41.clone()))
                        + (sha256_bit_col41.clone() * sum_bit_col347.clone()))
                        - (((M31_2.clone() * sum_bit_col347.clone())
                            * sum_bit_col271.clone())
                            * sha256_bit_col41.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col348.clone() * sum_bit_col272.clone())
                        + (sum_bit_col272.clone() * sha256_bit_col42.clone()))
                        + (sha256_bit_col42.clone() * sum_bit_col348.clone()))
                        - (((M31_2.clone() * sum_bit_col348.clone())
                            * sum_bit_col272.clone())
                            * sha256_bit_col42.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col349.clone() * sum_bit_col273.clone())
                        + (sum_bit_col273.clone() * sha256_bit_col43.clone()))
                        + (sha256_bit_col43.clone() * sum_bit_col349.clone()))
                        - (((M31_2.clone() * sum_bit_col349.clone())
                            * sum_bit_col273.clone())
                            * sha256_bit_col43.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col350.clone() * sum_bit_col274.clone())
                        + (sum_bit_col274.clone() * sha256_bit_col44.clone()))
                        + (sha256_bit_col44.clone() * sum_bit_col350.clone()))
                        - (((M31_2.clone() * sum_bit_col350.clone())
                            * sum_bit_col274.clone())
                            * sha256_bit_col44.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col351.clone() * sum_bit_col275.clone())
                        + (sum_bit_col275.clone() * sha256_bit_col45.clone()))
                        + (sha256_bit_col45.clone() * sum_bit_col351.clone()))
                        - (((M31_2.clone() * sum_bit_col351.clone())
                            * sum_bit_col275.clone())
                            * sha256_bit_col45.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col352.clone() * sum_bit_col276.clone())
                        + (sum_bit_col276.clone() * sha256_bit_col46.clone()))
                        + (sha256_bit_col46.clone() * sum_bit_col352.clone()))
                        - (((M31_2.clone() * sum_bit_col352.clone())
                            * sum_bit_col276.clone())
                            * sha256_bit_col46.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col353.clone() * sum_bit_col277.clone())
                        + (sum_bit_col277.clone() * sha256_bit_col47.clone()))
                        + (sha256_bit_col47.clone() * sum_bit_col353.clone()))
                        - (((M31_2.clone() * sum_bit_col353.clone())
                            * sum_bit_col277.clone())
                            * sha256_bit_col47.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col354.clone() * sum_bit_col278.clone())
                        + (sum_bit_col278.clone() * sha256_bit_col48.clone()))
                        + (sha256_bit_col48.clone() * sum_bit_col354.clone()))
                        - (((M31_2.clone() * sum_bit_col354.clone())
                            * sum_bit_col278.clone())
                            * sha256_bit_col48.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col355.clone() * sum_bit_col279.clone())
                        + (sum_bit_col279.clone() * sha256_bit_col49.clone()))
                        + (sha256_bit_col49.clone() * sum_bit_col355.clone()))
                        - (((M31_2.clone() * sum_bit_col355.clone())
                            * sum_bit_col279.clone())
                            * sha256_bit_col49.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col356.clone() * sum_bit_col280.clone())
                        + (sum_bit_col280.clone() * sha256_bit_col50.clone()))
                        + (sha256_bit_col50.clone() * sum_bit_col356.clone()))
                        - (((M31_2.clone() * sum_bit_col356.clone())
                            * sum_bit_col280.clone())
                            * sha256_bit_col50.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col357.clone() * sum_bit_col281.clone())
                        + (sum_bit_col281.clone() * sha256_bit_col51.clone()))
                        + (sha256_bit_col51.clone() * sum_bit_col357.clone()))
                        - (((M31_2.clone() * sum_bit_col357.clone())
                            * sum_bit_col281.clone())
                            * sha256_bit_col51.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col358.clone() * sum_bit_col282.clone())
                        + (sum_bit_col282.clone() * sha256_bit_col52.clone()))
                        + (sha256_bit_col52.clone() * sum_bit_col358.clone()))
                        - (((M31_2.clone() * sum_bit_col358.clone())
                            * sum_bit_col282.clone())
                            * sha256_bit_col52.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col359.clone() * sum_bit_col283.clone())
                        + (sum_bit_col283.clone() * sha256_bit_col53.clone()))
                        + (sha256_bit_col53.clone() * sum_bit_col359.clone()))
                        - (((M31_2.clone() * sum_bit_col359.clone())
                            * sum_bit_col283.clone())
                            * sha256_bit_col53.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col360.clone() * sum_bit_col284.clone())
                        + (sum_bit_col284.clone() * sha256_bit_col54.clone()))
                        + (sha256_bit_col54.clone() * sum_bit_col360.clone()))
                        - (((M31_2.clone() * sum_bit_col360.clone())
                            * sum_bit_col284.clone())
                            * sha256_bit_col54.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col361.clone() * sum_bit_col285.clone())
                        + (sum_bit_col285.clone() * sha256_bit_col55.clone()))
                        + (sha256_bit_col55.clone() * sum_bit_col361.clone()))
                        - (((M31_2.clone() * sum_bit_col361.clone())
                            * sum_bit_col285.clone())
                            * sha256_bit_col55.clone()))
                        * M31_32768.clone())))
                - (((((((((((((((sum_bit_col422.clone()
                    + (sum_bit_col423.clone() * M31_2.clone()))
                    + (sum_bit_col424.clone() * M31_4.clone()))
                    + (sum_bit_col425.clone() * M31_8.clone()))
                    + (sum_bit_col426.clone() * M31_16.clone()))
                    + (sum_bit_col427.clone() * M31_32.clone()))
                    + (sum_bit_col428.clone() * M31_64.clone()))
                    + (sum_bit_col429.clone() * M31_128.clone()))
                    + (sum_bit_col430.clone() * M31_256.clone()))
                    + (sum_bit_col431.clone() * M31_512.clone()))
                    + (sum_bit_col432.clone() * M31_1024.clone()))
                    + (sum_bit_col433.clone() * M31_2048.clone()))
                    + (sum_bit_col434.clone() * M31_4096.clone()))
                    + (sum_bit_col435.clone() * M31_8192.clone()))
                    + (sum_bit_col436.clone() * M31_16384.clone()))
                    + (sum_bit_col437.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_lo_bit_col438.clone()
                        + (carry_lo_bit_col439.clone() * M31_2.clone()))
                        + (carry_lo_bit_col440.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col441.clone() * (sum_bit_col441.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col442.clone() * (sum_bit_col442.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col443.clone() * (sum_bit_col443.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col444.clone() * (sum_bit_col444.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col445.clone() * (sum_bit_col445.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col446.clone() * (sum_bit_col446.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col447.clone() * (sum_bit_col447.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col448.clone() * (sum_bit_col448.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col449.clone() * (sum_bit_col449.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col450.clone() * (sum_bit_col450.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col451.clone() * (sum_bit_col451.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col452.clone() * (sum_bit_col452.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col453.clone() * (sum_bit_col453.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col454.clone() * (sum_bit_col454.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col455.clone() * (sum_bit_col455.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col456.clone() * (sum_bit_col456.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col457.clone() * (carry_hi_bit_col457.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col458.clone() * (carry_hi_bit_col458.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col459.clone() * (carry_hi_bit_col459.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            ((((((((((((((((((((((((sha256_bit_col184.clone()
                + (sha256_bit_col185.clone() * M31_2.clone()))
                + (sha256_bit_col186.clone() * M31_4.clone()))
                + (sha256_bit_col187.clone() * M31_8.clone()))
                + (sha256_bit_col188.clone() * M31_16.clone()))
                + (sha256_bit_col189.clone() * M31_32.clone()))
                + (sha256_bit_col190.clone() * M31_64.clone()))
                + (sha256_bit_col191.clone() * M31_128.clone()))
                + (sha256_bit_col192.clone() * M31_256.clone()))
                + (sha256_bit_col193.clone() * M31_512.clone()))
                + (sha256_bit_col194.clone() * M31_1024.clone()))
                + (sha256_bit_col195.clone() * M31_2048.clone()))
                + (sha256_bit_col196.clone() * M31_4096.clone()))
                + (sha256_bit_col197.clone() * M31_8192.clone()))
                + (sha256_bit_col198.clone() * M31_16384.clone()))
                + (sha256_bit_col199.clone() * M31_32768.clone()))
                + (((((((((((((((((((sum_bit_col333.clone()
                    + sum_bit_col338.clone())
                    + sum_bit_col317.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col333.clone()
                            * sum_bit_col338.clone())
                            + (sum_bit_col338.clone()
                                * sum_bit_col317.clone()))
                            + (sum_bit_col317.clone()
                                * sum_bit_col333.clone()))))
                    + (((M31_4.clone() * sum_bit_col333.clone())
                        * sum_bit_col338.clone())
                        * sum_bit_col317.clone()))
                    + (((((sum_bit_col334.clone()
                        + sum_bit_col339.clone())
                        + sum_bit_col318.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col334.clone()
                                * sum_bit_col339.clone())
                                + (sum_bit_col339.clone()
                                    * sum_bit_col318.clone()))
                                + (sum_bit_col318.clone()
                                    * sum_bit_col334.clone()))))
                        + (((M31_4.clone() * sum_bit_col334.clone())
                            * sum_bit_col339.clone())
                            * sum_bit_col318.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col335.clone()
                        + sum_bit_col340.clone())
                        + sum_bit_col319.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col335.clone()
                                * sum_bit_col340.clone())
                                + (sum_bit_col340.clone()
                                    * sum_bit_col319.clone()))
                                + (sum_bit_col319.clone()
                                    * sum_bit_col335.clone()))))
                        + (((M31_4.clone() * sum_bit_col335.clone())
                            * sum_bit_col340.clone())
                            * sum_bit_col319.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col336.clone()
                        + sum_bit_col341.clone())
                        + sum_bit_col320.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col336.clone()
                                * sum_bit_col341.clone())
                                + (sum_bit_col341.clone()
                                    * sum_bit_col320.clone()))
                                + (sum_bit_col320.clone()
                                    * sum_bit_col336.clone()))))
                        + (((M31_4.clone() * sum_bit_col336.clone())
                            * sum_bit_col341.clone())
                            * sum_bit_col320.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col337.clone()
                        + sum_bit_col342.clone())
                        + sum_bit_col321.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col337.clone()
                                * sum_bit_col342.clone())
                                + (sum_bit_col342.clone()
                                    * sum_bit_col321.clone()))
                                + (sum_bit_col321.clone()
                                    * sum_bit_col337.clone()))))
                        + (((M31_4.clone() * sum_bit_col337.clone())
                            * sum_bit_col342.clone())
                            * sum_bit_col321.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col338.clone() + sum_bit_col308.clone())
                        + sum_bit_col322.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col338.clone()
                                * sum_bit_col308.clone())
                                + (sum_bit_col308.clone()
                                    * sum_bit_col322.clone()))
                                + (sum_bit_col322.clone()
                                    * sum_bit_col338.clone()))))
                        + (((M31_4.clone() * sum_bit_col338.clone())
                            * sum_bit_col308.clone())
                            * sum_bit_col322.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col339.clone() + sum_bit_col309.clone())
                        + sum_bit_col323.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col339.clone()
                                * sum_bit_col309.clone())
                                + (sum_bit_col309.clone()
                                    * sum_bit_col323.clone()))
                                + (sum_bit_col323.clone()
                                    * sum_bit_col339.clone()))))
                        + (((M31_4.clone() * sum_bit_col339.clone())
                            * sum_bit_col309.clone())
                            * sum_bit_col323.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col340.clone() + sum_bit_col310.clone())
                        + sum_bit_col327.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col340.clone()
                                * sum_bit_col310.clone())
                                + (sum_bit_col310.clone()
                                    * sum_bit_col327.clone()))
                                + (sum_bit_col327.clone()
                                    * sum_bit_col340.clone()))))
                        + (((M31_4.clone() * sum_bit_col340.clone())
                            * sum_bit_col310.clone())
                            * sum_bit_col327.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col341.clone() + sum_bit_col311.clone())
                        + sum_bit_col328.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col341.clone()
                                * sum_bit_col311.clone())
                                + (sum_bit_col311.clone()
                                    * sum_bit_col328.clone()))
                                + (sum_bit_col328.clone()
                                    * sum_bit_col341.clone()))))
                        + (((M31_4.clone() * sum_bit_col341.clone())
                            * sum_bit_col311.clone())
                            * sum_bit_col328.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col342.clone() + sum_bit_col312.clone())
                        + sum_bit_col329.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col342.clone()
                                * sum_bit_col312.clone())
                                + (sum_bit_col312.clone()
                                    * sum_bit_col329.clone()))
                                + (sum_bit_col329.clone()
                                    * sum_bit_col342.clone()))))
                        + (((M31_4.clone() * sum_bit_col342.clone())
                            * sum_bit_col312.clone())
                            * sum_bit_col329.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col308.clone() + sum_bit_col313.clone())
                        + sum_bit_col330.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col308.clone()
                                * sum_bit_col313.clone())
                                + (sum_bit_col313.clone()
                                    * sum_bit_col330.clone()))
                                + (sum_bit_col330.clone()
                                    * sum_bit_col308.clone()))))
                        + (((M31_4.clone() * sum_bit_col308.clone())
                            * sum_bit_col313.clone())
                            * sum_bit_col330.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col309.clone() + sum_bit_col314.clone())
                        + sum_bit_col331.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col309.clone()
                                * sum_bit_col314.clone())
                                + (sum_bit_col314.clone()
                                    * sum_bit_col331.clone()))
                                + (sum_bit_col331.clone()
                                    * sum_bit_col309.clone()))))
                        + (((M31_4.clone() * sum_bit_col309.clone())
                            * sum_bit_col314.clone())
                            * sum_bit_col331.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col310.clone() + sum_bit_col315.clone())
                        + sum_bit_col332.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col310.clone()
                                * sum_bit_col315.clone())
                                + (sum_bit_col315.clone()
                                    * sum_bit_col332.clone()))
                                + (sum_bit_col332.clone()
                                    * sum_bit_col310.clone()))))
                        + (((M31_4.clone() * sum_bit_col310.clone())
                            * sum_bit_col315.clone())
                            * sum_bit_col332.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col311.clone() + sum_bit_col316.clone())
                        + sum_bit_col333.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col311.clone() * sum_bit_col316.clone())
                                + (sum_bit_col316.clone()
                                    * sum_bit_col333.clone()))
                                + (sum_bit_col333.clone()
                                    * sum_bit_col311.clone()))))
                        + (((M31_4.clone() * sum_bit_col311.clone())
                            * sum_bit_col316.clone())
                            * sum_bit_col333.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col312.clone() + sum_bit_col317.clone())
                        + sum_bit_col334.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col312.clone() * sum_bit_col317.clone())
                                + (sum_bit_col317.clone()
                                    * sum_bit_col334.clone()))
                                + (sum_bit_col334.clone() * sum_bit_col312.clone()))))
                        + (((M31_4.clone() * sum_bit_col312.clone())
                            * sum_bit_col317.clone())
                            * sum_bit_col334.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col313.clone() + sum_bit_col318.clone())
                        + sum_bit_col335.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col313.clone() * sum_bit_col318.clone())
                                + (sum_bit_col318.clone() * sum_bit_col335.clone()))
                                + (sum_bit_col335.clone() * sum_bit_col313.clone()))))
                        + (((M31_4.clone() * sum_bit_col313.clone())
                            * sum_bit_col318.clone())
                            * sum_bit_col335.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sha256_bit_col152.clone()
                    + (sum_bit_col327.clone()
                        * (sum_bit_col251.clone()
                            - sha256_bit_col152.clone())))
                    + ((sha256_bit_col153.clone()
                        + (sum_bit_col328.clone()
                            * (sum_bit_col252.clone()
                                - sha256_bit_col153.clone())))
                        * M31_2.clone()))
                    + ((sha256_bit_col154.clone()
                        + (sum_bit_col329.clone()
                            * (sum_bit_col253.clone()
                                - sha256_bit_col154.clone())))
                        * M31_4.clone()))
                    + ((sha256_bit_col155.clone()
                        + (sum_bit_col330.clone()
                            * (sum_bit_col254.clone()
                                - sha256_bit_col155.clone())))
                        * M31_8.clone()))
                    + ((sha256_bit_col156.clone()
                        + (sum_bit_col331.clone()
                            * (sum_bit_col255.clone()
                                - sha256_bit_col156.clone())))
                        * M31_16.clone()))
                    + ((sha256_bit_col157.clone()
                        + (sum_bit_col332.clone()
                            * (sum_bit_col256.clone()
                                - sha256_bit_col157.clone())))
                        * M31_32.clone()))
                    + ((sha256_bit_col158.clone()
                        + (sum_bit_col333.clone()
                            * (sum_bit_col257.clone()
                                - sha256_bit_col158.clone())))
                        * M31_64.clone()))
                    + ((sha256_bit_col159.clone()
                        + (sum_bit_col334.clone()
                            * (sum_bit_col258.clone()
                                - sha256_bit_col159.clone())))
                        * M31_128.clone()))
                    + ((sha256_bit_col160.clone()
                        + (sum_bit_col335.clone()
                            * (sum_bit_col259.clone()
                                - sha256_bit_col160.clone())))
                        * M31_256.clone()))
                    + ((sha256_bit_col161.clone()
                        + (sum_bit_col336.clone()
                            * (sum_bit_col260.clone()
                                - sha256_bit_col161.clone())))
                        * M31_512.clone()))
                    + ((sha256_bit_col162.clone()
                        + (sum_bit_col337.clone()
                            * (sum_bit_col261.clone() - sha256_bit_col162.clone())))
                        * M31_1024.clone()))
                    + ((sha256_bit_col163.clone()
                        + (sum_bit_col338.clone()
                            * (sum_bit_col262.clone() - sha256_bit_col163.clone())))
                        * M31_2048.clone()))
                    + ((sha256_bit_col164.clone()
                        + (sum_bit_col339.clone()
                            * (sum_bit_col263.clone() - sha256_bit_col164.clone())))
                        * M31_4096.clone()))
                    + ((sha256_bit_col165.clone()
                        + (sum_bit_col340.clone()
                            * (sum_bit_col264.clone() - sha256_bit_col165.clone())))
                        * M31_8192.clone()))
                    + ((sha256_bit_col166.clone()
                        + (sum_bit_col341.clone()
                            * (sum_bit_col265.clone() - sha256_bit_col166.clone())))
                        * M31_16384.clone()))
                    + ((sha256_bit_col167.clone()
                        + (sum_bit_col342.clone()
                            * (sum_bit_col266.clone() - sha256_bit_col167.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_hi_2.clone())
                + input_w_2_limb_1_col21.clone())
                + (((((((((((((((((((sum_bit_col367.clone()
                    + sum_bit_col378.clone())
                    + sum_bit_col352.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col367.clone()
                            * sum_bit_col378.clone())
                            + (sum_bit_col378.clone()
                                * sum_bit_col352.clone()))
                            + (sum_bit_col352.clone()
                                * sum_bit_col367.clone()))))
                    + (((M31_4.clone() * sum_bit_col367.clone())
                        * sum_bit_col378.clone())
                        * sum_bit_col352.clone()))
                    + (((((sum_bit_col368.clone() + sum_bit_col379.clone())
                        + sum_bit_col353.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col368.clone()
                                * sum_bit_col379.clone())
                                + (sum_bit_col379.clone()
                                    * sum_bit_col353.clone()))
                                + (sum_bit_col353.clone()
                                    * sum_bit_col368.clone()))))
                        + (((M31_4.clone() * sum_bit_col368.clone())
                            * sum_bit_col379.clone())
                            * sum_bit_col353.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col369.clone() + sum_bit_col380.clone())
                        + sum_bit_col354.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col369.clone()
                                * sum_bit_col380.clone())
                                + (sum_bit_col380.clone()
                                    * sum_bit_col354.clone()))
                                + (sum_bit_col354.clone()
                                    * sum_bit_col369.clone()))))
                        + (((M31_4.clone() * sum_bit_col369.clone())
                            * sum_bit_col380.clone())
                            * sum_bit_col354.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col370.clone() + sum_bit_col346.clone())
                        + sum_bit_col355.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col370.clone()
                                * sum_bit_col346.clone())
                                + (sum_bit_col346.clone()
                                    * sum_bit_col355.clone()))
                                + (sum_bit_col355.clone()
                                    * sum_bit_col370.clone()))))
                        + (((M31_4.clone() * sum_bit_col370.clone())
                            * sum_bit_col346.clone())
                            * sum_bit_col355.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col371.clone() + sum_bit_col347.clone())
                        + sum_bit_col356.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col371.clone()
                                * sum_bit_col347.clone())
                                + (sum_bit_col347.clone()
                                    * sum_bit_col356.clone()))
                                + (sum_bit_col356.clone()
                                    * sum_bit_col371.clone()))))
                        + (((M31_4.clone() * sum_bit_col371.clone())
                            * sum_bit_col347.clone())
                            * sum_bit_col356.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col372.clone() + sum_bit_col348.clone())
                        + sum_bit_col357.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col372.clone()
                                * sum_bit_col348.clone())
                                + (sum_bit_col348.clone()
                                    * sum_bit_col357.clone()))
                                + (sum_bit_col357.clone()
                                    * sum_bit_col372.clone()))))
                        + (((M31_4.clone() * sum_bit_col372.clone())
                            * sum_bit_col348.clone())
                            * sum_bit_col357.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col373.clone() + sum_bit_col349.clone())
                        + sum_bit_col358.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col373.clone()
                                * sum_bit_col349.clone())
                                + (sum_bit_col349.clone()
                                    * sum_bit_col358.clone()))
                                + (sum_bit_col358.clone()
                                    * sum_bit_col373.clone()))))
                        + (((M31_4.clone() * sum_bit_col373.clone())
                            * sum_bit_col349.clone())
                            * sum_bit_col358.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col374.clone() + sum_bit_col350.clone())
                        + sum_bit_col359.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col374.clone()
                                * sum_bit_col350.clone())
                                + (sum_bit_col350.clone()
                                    * sum_bit_col359.clone()))
                                + (sum_bit_col359.clone()
                                    * sum_bit_col374.clone()))))
                        + (((M31_4.clone() * sum_bit_col374.clone())
                            * sum_bit_col350.clone())
                            * sum_bit_col359.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col375.clone() + sum_bit_col351.clone())
                        + sum_bit_col360.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col375.clone()
                                * sum_bit_col351.clone())
                                + (sum_bit_col351.clone()
                                    * sum_bit_col360.clone()))
                                + (sum_bit_col360.clone()
                                    * sum_bit_col375.clone()))))
                        + (((M31_4.clone() * sum_bit_col375.clone())
                            * sum_bit_col351.clone())
                            * sum_bit_col360.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col376.clone() + sum_bit_col352.clone())
                        + sum_bit_col361.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col376.clone() * sum_bit_col352.clone())
                                + (sum_bit_col352.clone()
                                    * sum_bit_col361.clone()))
                                + (sum_bit_col361.clone()
                                    * sum_bit_col376.clone()))))
                        + (((M31_4.clone() * sum_bit_col376.clone())
                            * sum_bit_col352.clone())
                            * sum_bit_col361.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col377.clone() + sum_bit_col353.clone())
                        + sum_bit_col365.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col377.clone() * sum_bit_col353.clone())
                                + (sum_bit_col353.clone()
                                    * sum_bit_col365.clone()))
                                + (sum_bit_col365.clone() * sum_bit_col377.clone()))))
                        + (((M31_4.clone() * sum_bit_col377.clone())
                            * sum_bit_col353.clone())
                            * sum_bit_col365.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col378.clone() + sum_bit_col354.clone())
                        + sum_bit_col366.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col378.clone() * sum_bit_col354.clone())
                                + (sum_bit_col354.clone() * sum_bit_col366.clone()))
                                + (sum_bit_col366.clone() * sum_bit_col378.clone()))))
                        + (((M31_4.clone() * sum_bit_col378.clone())
                            * sum_bit_col354.clone())
                            * sum_bit_col366.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col379.clone() + sum_bit_col355.clone())
                        + sum_bit_col367.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col379.clone() * sum_bit_col355.clone())
                                + (sum_bit_col355.clone() * sum_bit_col367.clone()))
                                + (sum_bit_col367.clone() * sum_bit_col379.clone()))))
                        + (((M31_4.clone() * sum_bit_col379.clone())
                            * sum_bit_col355.clone())
                            * sum_bit_col367.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col380.clone() + sum_bit_col356.clone())
                        + sum_bit_col368.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col380.clone() * sum_bit_col356.clone())
                                + (sum_bit_col356.clone() * sum_bit_col368.clone()))
                                + (sum_bit_col368.clone() * sum_bit_col380.clone()))))
                        + (((M31_4.clone() * sum_bit_col380.clone())
                            * sum_bit_col356.clone())
                            * sum_bit_col368.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col346.clone() + sum_bit_col357.clone())
                        + sum_bit_col369.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col346.clone() * sum_bit_col357.clone())
                                + (sum_bit_col357.clone() * sum_bit_col369.clone()))
                                + (sum_bit_col369.clone() * sum_bit_col346.clone()))))
                        + (((M31_4.clone() * sum_bit_col346.clone())
                            * sum_bit_col357.clone())
                            * sum_bit_col369.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col347.clone() + sum_bit_col358.clone())
                        + sum_bit_col370.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col347.clone() * sum_bit_col358.clone())
                                + (sum_bit_col358.clone() * sum_bit_col370.clone()))
                                + (sum_bit_col370.clone() * sum_bit_col347.clone()))))
                        + (((M31_4.clone() * sum_bit_col347.clone())
                            * sum_bit_col358.clone())
                            * sum_bit_col370.clone()))
                        * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col365.clone()
                    * sum_bit_col289.clone())
                    + (sum_bit_col289.clone() * sha256_bit_col56.clone()))
                    + (sha256_bit_col56.clone() * sum_bit_col365.clone()))
                    - (((M31_2.clone() * sum_bit_col365.clone())
                        * sum_bit_col289.clone())
                        * sha256_bit_col56.clone()))
                    + (((((sum_bit_col366.clone() * sum_bit_col290.clone())
                        + (sum_bit_col290.clone()
                            * sha256_bit_col57.clone()))
                        + (sha256_bit_col57.clone() * sum_bit_col366.clone()))
                        - (((M31_2.clone() * sum_bit_col366.clone())
                            * sum_bit_col290.clone())
                            * sha256_bit_col57.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col367.clone() * sum_bit_col291.clone())
                        + (sum_bit_col291.clone() * sha256_bit_col58.clone()))
                        + (sha256_bit_col58.clone() * sum_bit_col367.clone()))
                        - (((M31_2.clone() * sum_bit_col367.clone())
                            * sum_bit_col291.clone())
                            * sha256_bit_col58.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col368.clone() * sum_bit_col292.clone())
                        + (sum_bit_col292.clone() * sha256_bit_col59.clone()))
                        + (sha256_bit_col59.clone() * sum_bit_col368.clone()))
                        - (((M31_2.clone() * sum_bit_col368.clone())
                            * sum_bit_col292.clone())
                            * sha256_bit_col59.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col369.clone() * sum_bit_col293.clone())
                        + (sum_bit_col293.clone() * sha256_bit_col60.clone()))
                        + (sha256_bit_col60.clone() * sum_bit_col369.clone()))
                        - (((M31_2.clone() * sum_bit_col369.clone())
                            * sum_bit_col293.clone())
                            * sha256_bit_col60.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col370.clone() * sum_bit_col294.clone())
                        + (sum_bit_col294.clone() * sha256_bit_col61.clone()))
                        + (sha256_bit_col61.clone() * sum_bit_col370.clone()))
                        - (((M31_2.clone() * sum_bit_col370.clone())
                            * sum_bit_col294.clone())
                            * sha256_bit_col61.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col371.clone() * sum_bit_col295.clone())
                        + (sum_bit_col295.clone() * sha256_bit_col62.clone()))
                        + (sha256_bit_col62.clone() * sum_bit_col371.clone()))
                        - (((M31_2.clone() * sum_bit_col371.clone())
                            * sum_bit_col295.clone())
                            * sha256_bit_col62.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col372.clone() * sum_bit_col296.clone())
                        + (sum_bit_col296.clone() * sha256_bit_col63.clone()))
                        + (sha256_bit_col63.clone() * sum_bit_col372.clone()))
                        - (((M31_2.clone() * sum_bit_col372.clone())
                            * sum_bit_col296.clone())
                            * sha256_bit_col63.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col373.clone() * sum_bit_col297.clone())
                        + (sum_bit_col297.clone() * sha256_bit_col64.clone()))
                        + (sha256_bit_col64.clone() * sum_bit_col373.clone()))
                        - (((M31_2.clone() * sum_bit_col373.clone())
                            * sum_bit_col297.clone())
                            * sha256_bit_col64.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col374.clone() * sum_bit_col298.clone())
                        + (sum_bit_col298.clone() * sha256_bit_col65.clone()))
                        + (sha256_bit_col65.clone() * sum_bit_col374.clone()))
                        - (((M31_2.clone() * sum_bit_col374.clone())
                            * sum_bit_col298.clone())
                            * sha256_bit_col65.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col375.clone() * sum_bit_col299.clone())
                        + (sum_bit_col299.clone() * sha256_bit_col66.clone()))
                        + (sha256_bit_col66.clone() * sum_bit_col375.clone()))
                        - (((M31_2.clone() * sum_bit_col375.clone())
                            * sum_bit_col299.clone())
                            * sha256_bit_col66.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col376.clone() * sum_bit_col300.clone())
                        + (sum_bit_col300.clone() * sha256_bit_col67.clone()))
                        + (sha256_bit_col67.clone() * sum_bit_col376.clone()))
                        - (((M31_2.clone() * sum_bit_col376.clone())
                            * sum_bit_col300.clone())
                            * sha256_bit_col67.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col377.clone() * sum_bit_col301.clone())
                        + (sum_bit_col301.clone() * sha256_bit_col68.clone()))
                        + (sha256_bit_col68.clone() * sum_bit_col377.clone()))
                        - (((M31_2.clone() * sum_bit_col377.clone())
                            * sum_bit_col301.clone())
                            * sha256_bit_col68.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col378.clone() * sum_bit_col302.clone())
                        + (sum_bit_col302.clone() * sha256_bit_col69.clone()))
                        + (sha256_bit_col69.clone() * sum_bit_col378.clone()))
                        - (((M31_2.clone() * sum_bit_col378.clone())
                            * sum_bit_col302.clone())
                            * sha256_bit_col69.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col379.clone() * sum_bit_col303.clone())
                        + (sum_bit_col303.clone() * sha256_bit_col70.clone()))
                        + (sha256_bit_col70.clone() * sum_bit_col379.clone()))
                        - (((M31_2.clone() * sum_bit_col379.clone())
                            * sum_bit_col303.clone())
                            * sha256_bit_col70.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col380.clone() * sum_bit_col304.clone())
                        + (sum_bit_col304.clone() * sha256_bit_col71.clone()))
                        + (sha256_bit_col71.clone() * sum_bit_col380.clone()))
                        - (((M31_2.clone() * sum_bit_col380.clone())
                            * sum_bit_col304.clone())
                            * sha256_bit_col71.clone()))
                        * M31_32768.clone())))
                + ((carry_lo_bit_col438.clone()
                    + (carry_lo_bit_col439.clone() * M31_2.clone()))
                    + (carry_lo_bit_col440.clone() * M31_4.clone())))
                - (((((((((((((((sum_bit_col441.clone()
                    + (sum_bit_col442.clone() * M31_2.clone()))
                    + (sum_bit_col443.clone() * M31_4.clone()))
                    + (sum_bit_col444.clone() * M31_8.clone()))
                    + (sum_bit_col445.clone() * M31_16.clone()))
                    + (sum_bit_col446.clone() * M31_32.clone()))
                    + (sum_bit_col447.clone() * M31_64.clone()))
                    + (sum_bit_col448.clone() * M31_128.clone()))
                    + (sum_bit_col449.clone() * M31_256.clone()))
                    + (sum_bit_col450.clone() * M31_512.clone()))
                    + (sum_bit_col451.clone() * M31_1024.clone()))
                    + (sum_bit_col452.clone() * M31_2048.clone()))
                    + (sum_bit_col453.clone() * M31_4096.clone()))
                    + (sum_bit_col454.clone() * M31_8192.clone()))
                    + (sum_bit_col455.clone() * M31_16384.clone()))
                    + (sum_bit_col456.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_hi_bit_col457.clone()
                        + (carry_hi_bit_col458.clone() * M31_2.clone()))
                        + (carry_hi_bit_col459.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col460.clone() * (sum_bit_col460.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col461.clone() * (sum_bit_col461.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col462.clone() * (sum_bit_col462.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col463.clone() * (sum_bit_col463.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col464.clone() * (sum_bit_col464.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col465.clone() * (sum_bit_col465.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col466.clone() * (sum_bit_col466.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col467.clone() * (sum_bit_col467.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col468.clone() * (sum_bit_col468.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col469.clone() * (sum_bit_col469.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col470.clone() * (sum_bit_col470.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col471.clone() * (sum_bit_col471.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col472.clone() * (sum_bit_col472.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col473.clone() * (sum_bit_col473.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col474.clone() * (sum_bit_col474.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col475.clone() * (sum_bit_col475.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col476.clone() * (carry_lo_bit_col476.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col477.clone() * (carry_lo_bit_col477.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col478.clone() * (carry_lo_bit_col478.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            ((((((((((((((((((((((sha256_bit_col40.clone()
                + (sha256_bit_col41.clone() * M31_2.clone()))
                + (sha256_bit_col42.clone() * M31_4.clone()))
                + (sha256_bit_col43.clone() * M31_8.clone()))
                + (sha256_bit_col44.clone() * M31_16.clone()))
                + (sha256_bit_col45.clone() * M31_32.clone()))
                + (sha256_bit_col46.clone() * M31_64.clone()))
                + (sha256_bit_col47.clone() * M31_128.clone()))
                + (sha256_bit_col48.clone() * M31_256.clone()))
                + (sha256_bit_col49.clone() * M31_512.clone()))
                + (sha256_bit_col50.clone() * M31_1024.clone()))
                + (sha256_bit_col51.clone() * M31_2048.clone()))
                + (sha256_bit_col52.clone() * M31_4096.clone()))
                + (sha256_bit_col53.clone() * M31_8192.clone()))
                + (sha256_bit_col54.clone() * M31_16384.clone()))
                + (sha256_bit_col55.clone() * M31_32768.clone()))
                + (((((((((((((((sha256_bit_col136.clone()
                    + (sha256_bit_col137.clone() * M31_2.clone()))
                    + (sha256_bit_col138.clone() * M31_4.clone()))
                    + (sha256_bit_col139.clone() * M31_8.clone()))
                    + (sha256_bit_col140.clone() * M31_16.clone()))
                    + (sha256_bit_col141.clone() * M31_32.clone()))
                    + (sha256_bit_col142.clone() * M31_64.clone()))
                    + (sha256_bit_col143.clone() * M31_128.clone()))
                    + (sha256_bit_col144.clone() * M31_256.clone()))
                    + (sha256_bit_col145.clone() * M31_512.clone()))
                    + (sha256_bit_col146.clone() * M31_1024.clone()))
                    + (sha256_bit_col147.clone() * M31_2048.clone()))
                    + (sha256_bit_col148.clone() * M31_4096.clone()))
                    + (sha256_bit_col149.clone() * M31_8192.clone()))
                    + (sha256_bit_col150.clone() * M31_16384.clone()))
                    + (sha256_bit_col151.clone() * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col390.clone()
                    + sum_bit_col395.clone())
                    + sum_bit_col412.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col390.clone()
                            * sum_bit_col395.clone())
                            + (sum_bit_col395.clone()
                                * sum_bit_col412.clone()))
                            + (sum_bit_col412.clone()
                                * sum_bit_col390.clone()))))
                    + (((M31_4.clone() * sum_bit_col390.clone())
                        * sum_bit_col395.clone())
                        * sum_bit_col412.clone()))
                    + (((((sum_bit_col391.clone()
                        + sum_bit_col396.clone())
                        + sum_bit_col413.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col391.clone()
                                * sum_bit_col396.clone())
                                + (sum_bit_col396.clone()
                                    * sum_bit_col413.clone()))
                                + (sum_bit_col413.clone()
                                    * sum_bit_col391.clone()))))
                        + (((M31_4.clone() * sum_bit_col391.clone())
                            * sum_bit_col396.clone())
                            * sum_bit_col413.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col392.clone() + sum_bit_col397.clone())
                        + sum_bit_col414.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col392.clone()
                                * sum_bit_col397.clone())
                                + (sum_bit_col397.clone()
                                    * sum_bit_col414.clone()))
                                + (sum_bit_col414.clone()
                                    * sum_bit_col392.clone()))))
                        + (((M31_4.clone() * sum_bit_col392.clone())
                            * sum_bit_col397.clone())
                            * sum_bit_col414.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col393.clone() + sum_bit_col398.clone())
                        + sum_bit_col415.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col393.clone()
                                * sum_bit_col398.clone())
                                + (sum_bit_col398.clone()
                                    * sum_bit_col415.clone()))
                                + (sum_bit_col415.clone()
                                    * sum_bit_col393.clone()))))
                        + (((M31_4.clone() * sum_bit_col393.clone())
                            * sum_bit_col398.clone())
                            * sum_bit_col415.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col394.clone() + sum_bit_col399.clone())
                        + sum_bit_col416.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col394.clone()
                                * sum_bit_col399.clone())
                                + (sum_bit_col399.clone()
                                    * sum_bit_col416.clone()))
                                + (sum_bit_col416.clone()
                                    * sum_bit_col394.clone()))))
                        + (((M31_4.clone() * sum_bit_col394.clone())
                            * sum_bit_col399.clone())
                            * sum_bit_col416.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col395.clone() + sum_bit_col403.clone())
                        + sum_bit_col417.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col395.clone()
                                * sum_bit_col403.clone())
                                + (sum_bit_col403.clone()
                                    * sum_bit_col417.clone()))
                                + (sum_bit_col417.clone()
                                    * sum_bit_col395.clone()))))
                        + (((M31_4.clone() * sum_bit_col395.clone())
                            * sum_bit_col403.clone())
                            * sum_bit_col417.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col396.clone() + sum_bit_col404.clone())
                        + sum_bit_col418.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col396.clone()
                                * sum_bit_col404.clone())
                                + (sum_bit_col404.clone()
                                    * sum_bit_col418.clone()))
                                + (sum_bit_col418.clone()
                                    * sum_bit_col396.clone()))))
                        + (((M31_4.clone() * sum_bit_col396.clone())
                            * sum_bit_col404.clone())
                            * sum_bit_col418.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col397.clone() + sum_bit_col405.clone())
                        + sum_bit_col384.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col397.clone()
                                * sum_bit_col405.clone())
                                + (sum_bit_col405.clone()
                                    * sum_bit_col384.clone()))
                                + (sum_bit_col384.clone()
                                    * sum_bit_col397.clone()))))
                        + (((M31_4.clone() * sum_bit_col397.clone())
                            * sum_bit_col405.clone())
                            * sum_bit_col384.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col398.clone() + sum_bit_col406.clone())
                        + sum_bit_col385.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col398.clone()
                                * sum_bit_col406.clone())
                                + (sum_bit_col406.clone()
                                    * sum_bit_col385.clone()))
                                + (sum_bit_col385.clone()
                                    * sum_bit_col398.clone()))))
                        + (((M31_4.clone() * sum_bit_col398.clone())
                            * sum_bit_col406.clone())
                            * sum_bit_col385.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col399.clone() + sum_bit_col407.clone())
                        + sum_bit_col386.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col399.clone()
                                * sum_bit_col407.clone())
                                + (sum_bit_col407.clone()
                                    * sum_bit_col386.clone()))
                                + (sum_bit_col386.clone()
                                    * sum_bit_col399.clone()))))
                        + (((M31_4.clone() * sum_bit_col399.clone())
                            * sum_bit_col407.clone())
                            * sum_bit_col386.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col403.clone() + sum_bit_col408.clone())
                        + sum_bit_col387.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col403.clone() * sum_bit_col408.clone())
                                + (sum_bit_col408.clone()
                                    * sum_bit_col387.clone()))
                                + (sum_bit_col387.clone()
                                    * sum_bit_col403.clone()))))
                        + (((M31_4.clone() * sum_bit_col403.clone())
                            * sum_bit_col408.clone())
                            * sum_bit_col387.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col404.clone() + sum_bit_col409.clone())
                        + sum_bit_col388.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col404.clone() * sum_bit_col409.clone())
                                + (sum_bit_col409.clone()
                                    * sum_bit_col388.clone()))
                                + (sum_bit_col388.clone() * sum_bit_col404.clone()))))
                        + (((M31_4.clone() * sum_bit_col404.clone())
                            * sum_bit_col409.clone())
                            * sum_bit_col388.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col405.clone() + sum_bit_col410.clone())
                        + sum_bit_col389.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col405.clone() * sum_bit_col410.clone())
                                + (sum_bit_col410.clone() * sum_bit_col389.clone()))
                                + (sum_bit_col389.clone() * sum_bit_col405.clone()))))
                        + (((M31_4.clone() * sum_bit_col405.clone())
                            * sum_bit_col410.clone())
                            * sum_bit_col389.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col406.clone() + sum_bit_col411.clone())
                        + sum_bit_col390.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col406.clone() * sum_bit_col411.clone())
                                + (sum_bit_col411.clone() * sum_bit_col390.clone()))
                                + (sum_bit_col390.clone() * sum_bit_col406.clone()))))
                        + (((M31_4.clone() * sum_bit_col406.clone())
                            * sum_bit_col411.clone())
                            * sum_bit_col390.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col407.clone() + sum_bit_col412.clone())
                        + sum_bit_col391.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col407.clone() * sum_bit_col412.clone())
                                + (sum_bit_col412.clone() * sum_bit_col391.clone()))
                                + (sum_bit_col391.clone() * sum_bit_col407.clone()))))
                        + (((M31_4.clone() * sum_bit_col407.clone())
                            * sum_bit_col412.clone())
                            * sum_bit_col391.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col408.clone() + sum_bit_col413.clone())
                        + sum_bit_col392.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col408.clone() * sum_bit_col413.clone())
                                + (sum_bit_col413.clone() * sum_bit_col392.clone()))
                                + (sum_bit_col392.clone() * sum_bit_col408.clone()))))
                        + (((M31_4.clone() * sum_bit_col408.clone())
                            * sum_bit_col413.clone())
                            * sum_bit_col392.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sum_bit_col232.clone()
                    + (sum_bit_col384.clone()
                        * (sum_bit_col308.clone() - sum_bit_col232.clone())))
                    + ((sum_bit_col233.clone()
                        + (sum_bit_col385.clone()
                            * (sum_bit_col309.clone()
                                - sum_bit_col233.clone())))
                        * M31_2.clone()))
                    + ((sum_bit_col234.clone()
                        + (sum_bit_col386.clone()
                            * (sum_bit_col310.clone()
                                - sum_bit_col234.clone())))
                        * M31_4.clone()))
                    + ((sum_bit_col235.clone()
                        + (sum_bit_col387.clone()
                            * (sum_bit_col311.clone()
                                - sum_bit_col235.clone())))
                        * M31_8.clone()))
                    + ((sum_bit_col236.clone()
                        + (sum_bit_col388.clone()
                            * (sum_bit_col312.clone() - sum_bit_col236.clone())))
                        * M31_16.clone()))
                    + ((sum_bit_col237.clone()
                        + (sum_bit_col389.clone()
                            * (sum_bit_col313.clone() - sum_bit_col237.clone())))
                        * M31_32.clone()))
                    + ((sum_bit_col238.clone()
                        + (sum_bit_col390.clone()
                            * (sum_bit_col314.clone() - sum_bit_col238.clone())))
                        * M31_64.clone()))
                    + ((sum_bit_col239.clone()
                        + (sum_bit_col391.clone()
                            * (sum_bit_col315.clone() - sum_bit_col239.clone())))
                        * M31_128.clone()))
                    + ((sum_bit_col240.clone()
                        + (sum_bit_col392.clone()
                            * (sum_bit_col316.clone() - sum_bit_col240.clone())))
                        * M31_256.clone()))
                    + ((sum_bit_col241.clone()
                        + (sum_bit_col393.clone()
                            * (sum_bit_col317.clone() - sum_bit_col241.clone())))
                        * M31_512.clone()))
                    + ((sum_bit_col242.clone()
                        + (sum_bit_col394.clone()
                            * (sum_bit_col318.clone() - sum_bit_col242.clone())))
                        * M31_1024.clone()))
                    + ((sum_bit_col243.clone()
                        + (sum_bit_col395.clone()
                            * (sum_bit_col319.clone() - sum_bit_col243.clone())))
                        * M31_2048.clone()))
                    + ((sum_bit_col244.clone()
                        + (sum_bit_col396.clone()
                            * (sum_bit_col320.clone() - sum_bit_col244.clone())))
                        * M31_4096.clone()))
                    + ((sum_bit_col245.clone()
                        + (sum_bit_col397.clone()
                            * (sum_bit_col321.clone() - sum_bit_col245.clone())))
                        * M31_8192.clone()))
                    + ((sum_bit_col246.clone()
                        + (sum_bit_col398.clone()
                            * (sum_bit_col322.clone() - sum_bit_col246.clone())))
                        * M31_16384.clone()))
                    + ((sum_bit_col247.clone()
                        + (sum_bit_col399.clone()
                            * (sum_bit_col323.clone() - sum_bit_col247.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_lo_3.clone())
                + input_w_3_limb_0_col22.clone())
                - (((((((((((((((sum_bit_col460.clone()
                    + (sum_bit_col461.clone() * M31_2.clone()))
                    + (sum_bit_col462.clone() * M31_4.clone()))
                    + (sum_bit_col463.clone() * M31_8.clone()))
                    + (sum_bit_col464.clone() * M31_16.clone()))
                    + (sum_bit_col465.clone() * M31_32.clone()))
                    + (sum_bit_col466.clone() * M31_64.clone()))
                    + (sum_bit_col467.clone() * M31_128.clone()))
                    + (sum_bit_col468.clone() * M31_256.clone()))
                    + (sum_bit_col469.clone() * M31_512.clone()))
                    + (sum_bit_col470.clone() * M31_1024.clone()))
                    + (sum_bit_col471.clone() * M31_2048.clone()))
                    + (sum_bit_col472.clone() * M31_4096.clone()))
                    + (sum_bit_col473.clone() * M31_8192.clone()))
                    + (sum_bit_col474.clone() * M31_16384.clone()))
                    + (sum_bit_col475.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_lo_bit_col476.clone()
                        + (carry_lo_bit_col477.clone() * M31_2.clone()))
                        + (carry_lo_bit_col478.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col479.clone() * (sum_bit_col479.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col480.clone() * (sum_bit_col480.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col481.clone() * (sum_bit_col481.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col482.clone() * (sum_bit_col482.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col483.clone() * (sum_bit_col483.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col484.clone() * (sum_bit_col484.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col485.clone() * (sum_bit_col485.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col486.clone() * (sum_bit_col486.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col487.clone() * (sum_bit_col487.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col488.clone() * (sum_bit_col488.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col489.clone() * (sum_bit_col489.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col490.clone() * (sum_bit_col490.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col491.clone() * (sum_bit_col491.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col492.clone() * (sum_bit_col492.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col493.clone() * (sum_bit_col493.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col494.clone() * (sum_bit_col494.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col495.clone() * (carry_hi_bit_col495.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col496.clone() * (carry_hi_bit_col496.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col497.clone() * (carry_hi_bit_col497.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            (((((((((((((((((((((((sha256_bit_col56.clone()
                + (sha256_bit_col57.clone() * M31_2.clone()))
                + (sha256_bit_col58.clone() * M31_4.clone()))
                + (sha256_bit_col59.clone() * M31_8.clone()))
                + (sha256_bit_col60.clone() * M31_16.clone()))
                + (sha256_bit_col61.clone() * M31_32.clone()))
                + (sha256_bit_col62.clone() * M31_64.clone()))
                + (sha256_bit_col63.clone() * M31_128.clone()))
                + (sha256_bit_col64.clone() * M31_256.clone()))
                + (sha256_bit_col65.clone() * M31_512.clone()))
                + (sha256_bit_col66.clone() * M31_1024.clone()))
                + (sha256_bit_col67.clone() * M31_2048.clone()))
                + (sha256_bit_col68.clone() * M31_4096.clone()))
                + (sha256_bit_col69.clone() * M31_8192.clone()))
                + (sha256_bit_col70.clone() * M31_16384.clone()))
                + (sha256_bit_col71.clone() * M31_32768.clone()))
                + (((((((((((((((sha256_bit_col152.clone()
                    + (sha256_bit_col153.clone() * M31_2.clone()))
                    + (sha256_bit_col154.clone() * M31_4.clone()))
                    + (sha256_bit_col155.clone() * M31_8.clone()))
                    + (sha256_bit_col156.clone() * M31_16.clone()))
                    + (sha256_bit_col157.clone() * M31_32.clone()))
                    + (sha256_bit_col158.clone() * M31_64.clone()))
                    + (sha256_bit_col159.clone() * M31_128.clone()))
                    + (sha256_bit_col160.clone() * M31_256.clone()))
                    + (sha256_bit_col161.clone() * M31_512.clone()))
                    + (sha256_bit_col162.clone() * M31_1024.clone()))
                    + (sha256_bit_col163.clone() * M31_2048.clone()))
                    + (sha256_bit_col164.clone() * M31_4096.clone()))
                    + (sha256_bit_col165.clone() * M31_8192.clone()))
                    + (sha256_bit_col166.clone() * M31_16384.clone()))
                    + (sha256_bit_col167.clone() * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col409.clone()
                    + sum_bit_col414.clone())
                    + sum_bit_col393.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col409.clone()
                            * sum_bit_col414.clone())
                            + (sum_bit_col414.clone()
                                * sum_bit_col393.clone()))
                            + (sum_bit_col393.clone()
                                * sum_bit_col409.clone()))))
                    + (((M31_4.clone() * sum_bit_col409.clone())
                        * sum_bit_col414.clone())
                        * sum_bit_col393.clone()))
                    + (((((sum_bit_col410.clone()
                        + sum_bit_col415.clone())
                        + sum_bit_col394.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col410.clone()
                                * sum_bit_col415.clone())
                                + (sum_bit_col415.clone()
                                    * sum_bit_col394.clone()))
                                + (sum_bit_col394.clone()
                                    * sum_bit_col410.clone()))))
                        + (((M31_4.clone() * sum_bit_col410.clone())
                            * sum_bit_col415.clone())
                            * sum_bit_col394.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col411.clone()
                        + sum_bit_col416.clone())
                        + sum_bit_col395.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col411.clone()
                                * sum_bit_col416.clone())
                                + (sum_bit_col416.clone()
                                    * sum_bit_col395.clone()))
                                + (sum_bit_col395.clone()
                                    * sum_bit_col411.clone()))))
                        + (((M31_4.clone() * sum_bit_col411.clone())
                            * sum_bit_col416.clone())
                            * sum_bit_col395.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col412.clone() + sum_bit_col417.clone())
                        + sum_bit_col396.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col412.clone()
                                * sum_bit_col417.clone())
                                + (sum_bit_col417.clone()
                                    * sum_bit_col396.clone()))
                                + (sum_bit_col396.clone()
                                    * sum_bit_col412.clone()))))
                        + (((M31_4.clone() * sum_bit_col412.clone())
                            * sum_bit_col417.clone())
                            * sum_bit_col396.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col413.clone() + sum_bit_col418.clone())
                        + sum_bit_col397.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col413.clone()
                                * sum_bit_col418.clone())
                                + (sum_bit_col418.clone()
                                    * sum_bit_col397.clone()))
                                + (sum_bit_col397.clone()
                                    * sum_bit_col413.clone()))))
                        + (((M31_4.clone() * sum_bit_col413.clone())
                            * sum_bit_col418.clone())
                            * sum_bit_col397.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col414.clone() + sum_bit_col384.clone())
                        + sum_bit_col398.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col414.clone()
                                * sum_bit_col384.clone())
                                + (sum_bit_col384.clone()
                                    * sum_bit_col398.clone()))
                                + (sum_bit_col398.clone()
                                    * sum_bit_col414.clone()))))
                        + (((M31_4.clone() * sum_bit_col414.clone())
                            * sum_bit_col384.clone())
                            * sum_bit_col398.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col415.clone() + sum_bit_col385.clone())
                        + sum_bit_col399.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col415.clone()
                                * sum_bit_col385.clone())
                                + (sum_bit_col385.clone()
                                    * sum_bit_col399.clone()))
                                + (sum_bit_col399.clone()
                                    * sum_bit_col415.clone()))))
                        + (((M31_4.clone() * sum_bit_col415.clone())
                            * sum_bit_col385.clone())
                            * sum_bit_col399.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col416.clone() + sum_bit_col386.clone())
                        + sum_bit_col403.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col416.clone()
                                * sum_bit_col386.clone())
                                + (sum_bit_col386.clone()
                                    * sum_bit_col403.clone()))
                                + (sum_bit_col403.clone()
                                    * sum_bit_col416.clone()))))
                        + (((M31_4.clone() * sum_bit_col416.clone())
                            * sum_bit_col386.clone())
                            * sum_bit_col403.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col417.clone() + sum_bit_col387.clone())
                        + sum_bit_col404.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col417.clone()
                                * sum_bit_col387.clone())
                                + (sum_bit_col387.clone()
                                    * sum_bit_col404.clone()))
                                + (sum_bit_col404.clone()
                                    * sum_bit_col417.clone()))))
                        + (((M31_4.clone() * sum_bit_col417.clone())
                            * sum_bit_col387.clone())
                            * sum_bit_col404.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col418.clone() + sum_bit_col388.clone())
                        + sum_bit_col405.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col418.clone()
                                * sum_bit_col388.clone())
                                + (sum_bit_col388.clone()
                                    * sum_bit_col405.clone()))
                                + (sum_bit_col405.clone()
                                    * sum_bit_col418.clone()))))
                        + (((M31_4.clone() * sum_bit_col418.clone())
                            * sum_bit_col388.clone())
                            * sum_bit_col405.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col384.clone() + sum_bit_col389.clone())
                        + sum_bit_col406.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col384.clone()
                                * sum_bit_col389.clone())
                                + (sum_bit_col389.clone()
                                    * sum_bit_col406.clone()))
                                + (sum_bit_col406.clone()
                                    * sum_bit_col384.clone()))))
                        + (((M31_4.clone() * sum_bit_col384.clone())
                            * sum_bit_col389.clone())
                            * sum_bit_col406.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col385.clone() + sum_bit_col390.clone())
                        + sum_bit_col407.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col385.clone() * sum_bit_col390.clone())
                                + (sum_bit_col390.clone()
                                    * sum_bit_col407.clone()))
                                + (sum_bit_col407.clone()
                                    * sum_bit_col385.clone()))))
                        + (((M31_4.clone() * sum_bit_col385.clone())
                            * sum_bit_col390.clone())
                            * sum_bit_col407.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col386.clone() + sum_bit_col391.clone())
                        + sum_bit_col408.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col386.clone() * sum_bit_col391.clone())
                                + (sum_bit_col391.clone()
                                    * sum_bit_col408.clone()))
                                + (sum_bit_col408.clone() * sum_bit_col386.clone()))))
                        + (((M31_4.clone() * sum_bit_col386.clone())
                            * sum_bit_col391.clone())
                            * sum_bit_col408.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col387.clone() + sum_bit_col392.clone())
                        + sum_bit_col409.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col387.clone() * sum_bit_col392.clone())
                                + (sum_bit_col392.clone() * sum_bit_col409.clone()))
                                + (sum_bit_col409.clone() * sum_bit_col387.clone()))))
                        + (((M31_4.clone() * sum_bit_col387.clone())
                            * sum_bit_col392.clone())
                            * sum_bit_col409.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col388.clone() + sum_bit_col393.clone())
                        + sum_bit_col410.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col388.clone() * sum_bit_col393.clone())
                                + (sum_bit_col393.clone() * sum_bit_col410.clone()))
                                + (sum_bit_col410.clone() * sum_bit_col388.clone()))))
                        + (((M31_4.clone() * sum_bit_col388.clone())
                            * sum_bit_col393.clone())
                            * sum_bit_col410.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col389.clone() + sum_bit_col394.clone())
                        + sum_bit_col411.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col389.clone() * sum_bit_col394.clone())
                                + (sum_bit_col394.clone() * sum_bit_col411.clone()))
                                + (sum_bit_col411.clone() * sum_bit_col389.clone()))))
                        + (((M31_4.clone() * sum_bit_col389.clone())
                            * sum_bit_col394.clone())
                            * sum_bit_col411.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sum_bit_col251.clone()
                    + (sum_bit_col403.clone()
                        * (sum_bit_col327.clone() - sum_bit_col251.clone())))
                    + ((sum_bit_col252.clone()
                        + (sum_bit_col404.clone()
                            * (sum_bit_col328.clone()
                                - sum_bit_col252.clone())))
                        * M31_2.clone()))
                    + ((sum_bit_col253.clone()
                        + (sum_bit_col405.clone()
                            * (sum_bit_col329.clone()
                                - sum_bit_col253.clone())))
                        * M31_4.clone()))
                    + ((sum_bit_col254.clone()
                        + (sum_bit_col406.clone()
                            * (sum_bit_col330.clone()
                                - sum_bit_col254.clone())))
                        * M31_8.clone()))
                    + ((sum_bit_col255.clone()
                        + (sum_bit_col407.clone()
                            * (sum_bit_col331.clone()
                                - sum_bit_col255.clone())))
                        * M31_16.clone()))
                    + ((sum_bit_col256.clone()
                        + (sum_bit_col408.clone()
                            * (sum_bit_col332.clone() - sum_bit_col256.clone())))
                        * M31_32.clone()))
                    + ((sum_bit_col257.clone()
                        + (sum_bit_col409.clone()
                            * (sum_bit_col333.clone() - sum_bit_col257.clone())))
                        * M31_64.clone()))
                    + ((sum_bit_col258.clone()
                        + (sum_bit_col410.clone()
                            * (sum_bit_col334.clone() - sum_bit_col258.clone())))
                        * M31_128.clone()))
                    + ((sum_bit_col259.clone()
                        + (sum_bit_col411.clone()
                            * (sum_bit_col335.clone() - sum_bit_col259.clone())))
                        * M31_256.clone()))
                    + ((sum_bit_col260.clone()
                        + (sum_bit_col412.clone()
                            * (sum_bit_col336.clone() - sum_bit_col260.clone())))
                        * M31_512.clone()))
                    + ((sum_bit_col261.clone()
                        + (sum_bit_col413.clone()
                            * (sum_bit_col337.clone() - sum_bit_col261.clone())))
                        * M31_1024.clone()))
                    + ((sum_bit_col262.clone()
                        + (sum_bit_col414.clone()
                            * (sum_bit_col338.clone() - sum_bit_col262.clone())))
                        * M31_2048.clone()))
                    + ((sum_bit_col263.clone()
                        + (sum_bit_col415.clone()
                            * (sum_bit_col339.clone() - sum_bit_col263.clone())))
                        * M31_4096.clone()))
                    + ((sum_bit_col264.clone()
                        + (sum_bit_col416.clone()
                            * (sum_bit_col340.clone() - sum_bit_col264.clone())))
                        * M31_8192.clone()))
                    + ((sum_bit_col265.clone()
                        + (sum_bit_col417.clone()
                            * (sum_bit_col341.clone() - sum_bit_col265.clone())))
                        * M31_16384.clone()))
                    + ((sum_bit_col266.clone()
                        + (sum_bit_col418.clone()
                            * (sum_bit_col342.clone() - sum_bit_col266.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_hi_3.clone())
                + input_w_3_limb_1_col23.clone())
                + ((carry_lo_bit_col476.clone()
                    + (carry_lo_bit_col477.clone() * M31_2.clone()))
                    + (carry_lo_bit_col478.clone() * M31_4.clone())))
                - (((((((((((((((sum_bit_col479.clone()
                    + (sum_bit_col480.clone() * M31_2.clone()))
                    + (sum_bit_col481.clone() * M31_4.clone()))
                    + (sum_bit_col482.clone() * M31_8.clone()))
                    + (sum_bit_col483.clone() * M31_16.clone()))
                    + (sum_bit_col484.clone() * M31_32.clone()))
                    + (sum_bit_col485.clone() * M31_64.clone()))
                    + (sum_bit_col486.clone() * M31_128.clone()))
                    + (sum_bit_col487.clone() * M31_256.clone()))
                    + (sum_bit_col488.clone() * M31_512.clone()))
                    + (sum_bit_col489.clone() * M31_1024.clone()))
                    + (sum_bit_col490.clone() * M31_2048.clone()))
                    + (sum_bit_col491.clone() * M31_4096.clone()))
                    + (sum_bit_col492.clone() * M31_8192.clone()))
                    + (sum_bit_col493.clone() * M31_16384.clone()))
                    + (sum_bit_col494.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_hi_bit_col495.clone()
                        + (carry_hi_bit_col496.clone() * M31_2.clone()))
                        + (carry_hi_bit_col497.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col498.clone() * (sum_bit_col498.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col499.clone() * (sum_bit_col499.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col500.clone() * (sum_bit_col500.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col501.clone() * (sum_bit_col501.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col502.clone() * (sum_bit_col502.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col503.clone() * (sum_bit_col503.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col504.clone() * (sum_bit_col504.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col505.clone() * (sum_bit_col505.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col506.clone() * (sum_bit_col506.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col507.clone() * (sum_bit_col507.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col508.clone() * (sum_bit_col508.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col509.clone() * (sum_bit_col509.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col510.clone() * (sum_bit_col510.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col511.clone() * (sum_bit_col511.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col512.clone() * (sum_bit_col512.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col513.clone() * (sum_bit_col513.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col514.clone() * (carry_lo_bit_col514.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col515.clone() * (carry_lo_bit_col515.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col516.clone() * (carry_lo_bit_col516.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            (((((((((((((((((((((((sha256_bit_col136.clone()
                + (sha256_bit_col137.clone() * M31_2.clone()))
                + (sha256_bit_col138.clone() * M31_4.clone()))
                + (sha256_bit_col139.clone() * M31_8.clone()))
                + (sha256_bit_col140.clone() * M31_16.clone()))
                + (sha256_bit_col141.clone() * M31_32.clone()))
                + (sha256_bit_col142.clone() * M31_64.clone()))
                + (sha256_bit_col143.clone() * M31_128.clone()))
                + (sha256_bit_col144.clone() * M31_256.clone()))
                + (sha256_bit_col145.clone() * M31_512.clone()))
                + (sha256_bit_col146.clone() * M31_1024.clone()))
                + (sha256_bit_col147.clone() * M31_2048.clone()))
                + (sha256_bit_col148.clone() * M31_4096.clone()))
                + (sha256_bit_col149.clone() * M31_8192.clone()))
                + (sha256_bit_col150.clone() * M31_16384.clone()))
                + (sha256_bit_col151.clone() * M31_32768.clone()))
                + (((((((((((((((((((sum_bit_col390.clone()
                    + sum_bit_col395.clone())
                    + sum_bit_col412.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col390.clone()
                            * sum_bit_col395.clone())
                            + (sum_bit_col395.clone()
                                * sum_bit_col412.clone()))
                            + (sum_bit_col412.clone()
                                * sum_bit_col390.clone()))))
                    + (((M31_4.clone() * sum_bit_col390.clone())
                        * sum_bit_col395.clone())
                        * sum_bit_col412.clone()))
                    + (((((sum_bit_col391.clone()
                        + sum_bit_col396.clone())
                        + sum_bit_col413.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col391.clone()
                                * sum_bit_col396.clone())
                                + (sum_bit_col396.clone()
                                    * sum_bit_col413.clone()))
                                + (sum_bit_col413.clone()
                                    * sum_bit_col391.clone()))))
                        + (((M31_4.clone() * sum_bit_col391.clone())
                            * sum_bit_col396.clone())
                            * sum_bit_col413.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col392.clone()
                        + sum_bit_col397.clone())
                        + sum_bit_col414.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col392.clone()
                                * sum_bit_col397.clone())
                                + (sum_bit_col397.clone()
                                    * sum_bit_col414.clone()))
                                + (sum_bit_col414.clone()
                                    * sum_bit_col392.clone()))))
                        + (((M31_4.clone() * sum_bit_col392.clone())
                            * sum_bit_col397.clone())
                            * sum_bit_col414.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col393.clone()
                        + sum_bit_col398.clone())
                        + sum_bit_col415.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col393.clone()
                                * sum_bit_col398.clone())
                                + (sum_bit_col398.clone()
                                    * sum_bit_col415.clone()))
                                + (sum_bit_col415.clone()
                                    * sum_bit_col393.clone()))))
                        + (((M31_4.clone() * sum_bit_col393.clone())
                            * sum_bit_col398.clone())
                            * sum_bit_col415.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col394.clone() + sum_bit_col399.clone())
                        + sum_bit_col416.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col394.clone()
                                * sum_bit_col399.clone())
                                + (sum_bit_col399.clone()
                                    * sum_bit_col416.clone()))
                                + (sum_bit_col416.clone()
                                    * sum_bit_col394.clone()))))
                        + (((M31_4.clone() * sum_bit_col394.clone())
                            * sum_bit_col399.clone())
                            * sum_bit_col416.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col395.clone() + sum_bit_col403.clone())
                        + sum_bit_col417.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col395.clone()
                                * sum_bit_col403.clone())
                                + (sum_bit_col403.clone()
                                    * sum_bit_col417.clone()))
                                + (sum_bit_col417.clone()
                                    * sum_bit_col395.clone()))))
                        + (((M31_4.clone() * sum_bit_col395.clone())
                            * sum_bit_col403.clone())
                            * sum_bit_col417.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col396.clone() + sum_bit_col404.clone())
                        + sum_bit_col418.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col396.clone()
                                * sum_bit_col404.clone())
                                + (sum_bit_col404.clone()
                                    * sum_bit_col418.clone()))
                                + (sum_bit_col418.clone()
                                    * sum_bit_col396.clone()))))
                        + (((M31_4.clone() * sum_bit_col396.clone())
                            * sum_bit_col404.clone())
                            * sum_bit_col418.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col397.clone() + sum_bit_col405.clone())
                        + sum_bit_col384.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col397.clone()
                                * sum_bit_col405.clone())
                                + (sum_bit_col405.clone()
                                    * sum_bit_col384.clone()))
                                + (sum_bit_col384.clone()
                                    * sum_bit_col397.clone()))))
                        + (((M31_4.clone() * sum_bit_col397.clone())
                            * sum_bit_col405.clone())
                            * sum_bit_col384.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col398.clone() + sum_bit_col406.clone())
                        + sum_bit_col385.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col398.clone()
                                * sum_bit_col406.clone())
                                + (sum_bit_col406.clone()
                                    * sum_bit_col385.clone()))
                                + (sum_bit_col385.clone()
                                    * sum_bit_col398.clone()))))
                        + (((M31_4.clone() * sum_bit_col398.clone())
                            * sum_bit_col406.clone())
                            * sum_bit_col385.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col399.clone() + sum_bit_col407.clone())
                        + sum_bit_col386.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col399.clone()
                                * sum_bit_col407.clone())
                                + (sum_bit_col407.clone()
                                    * sum_bit_col386.clone()))
                                + (sum_bit_col386.clone()
                                    * sum_bit_col399.clone()))))
                        + (((M31_4.clone() * sum_bit_col399.clone())
                            * sum_bit_col407.clone())
                            * sum_bit_col386.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col403.clone() + sum_bit_col408.clone())
                        + sum_bit_col387.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col403.clone()
                                * sum_bit_col408.clone())
                                + (sum_bit_col408.clone()
                                    * sum_bit_col387.clone()))
                                + (sum_bit_col387.clone()
                                    * sum_bit_col403.clone()))))
                        + (((M31_4.clone() * sum_bit_col403.clone())
                            * sum_bit_col408.clone())
                            * sum_bit_col387.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col404.clone() + sum_bit_col409.clone())
                        + sum_bit_col388.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col404.clone()
                                * sum_bit_col409.clone())
                                + (sum_bit_col409.clone()
                                    * sum_bit_col388.clone()))
                                + (sum_bit_col388.clone()
                                    * sum_bit_col404.clone()))))
                        + (((M31_4.clone() * sum_bit_col404.clone())
                            * sum_bit_col409.clone())
                            * sum_bit_col388.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col405.clone() + sum_bit_col410.clone())
                        + sum_bit_col389.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col405.clone() * sum_bit_col410.clone())
                                + (sum_bit_col410.clone()
                                    * sum_bit_col389.clone()))
                                + (sum_bit_col389.clone()
                                    * sum_bit_col405.clone()))))
                        + (((M31_4.clone() * sum_bit_col405.clone())
                            * sum_bit_col410.clone())
                            * sum_bit_col389.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col406.clone() + sum_bit_col411.clone())
                        + sum_bit_col390.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col406.clone() * sum_bit_col411.clone())
                                + (sum_bit_col411.clone()
                                    * sum_bit_col390.clone()))
                                + (sum_bit_col390.clone() * sum_bit_col406.clone()))))
                        + (((M31_4.clone() * sum_bit_col406.clone())
                            * sum_bit_col411.clone())
                            * sum_bit_col390.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col407.clone() + sum_bit_col412.clone())
                        + sum_bit_col391.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col407.clone() * sum_bit_col412.clone())
                                + (sum_bit_col412.clone() * sum_bit_col391.clone()))
                                + (sum_bit_col391.clone() * sum_bit_col407.clone()))))
                        + (((M31_4.clone() * sum_bit_col407.clone())
                            * sum_bit_col412.clone())
                            * sum_bit_col391.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col408.clone() + sum_bit_col413.clone())
                        + sum_bit_col392.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col408.clone() * sum_bit_col413.clone())
                                + (sum_bit_col413.clone() * sum_bit_col392.clone()))
                                + (sum_bit_col392.clone() * sum_bit_col408.clone()))))
                        + (((M31_4.clone() * sum_bit_col408.clone())
                            * sum_bit_col413.clone())
                            * sum_bit_col392.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sum_bit_col232.clone()
                    + (sum_bit_col384.clone()
                        * (sum_bit_col308.clone() - sum_bit_col232.clone())))
                    + ((sum_bit_col233.clone()
                        + (sum_bit_col385.clone()
                            * (sum_bit_col309.clone()
                                - sum_bit_col233.clone())))
                        * M31_2.clone()))
                    + ((sum_bit_col234.clone()
                        + (sum_bit_col386.clone()
                            * (sum_bit_col310.clone()
                                - sum_bit_col234.clone())))
                        * M31_4.clone()))
                    + ((sum_bit_col235.clone()
                        + (sum_bit_col387.clone()
                            * (sum_bit_col311.clone()
                                - sum_bit_col235.clone())))
                        * M31_8.clone()))
                    + ((sum_bit_col236.clone()
                        + (sum_bit_col388.clone()
                            * (sum_bit_col312.clone()
                                - sum_bit_col236.clone())))
                        * M31_16.clone()))
                    + ((sum_bit_col237.clone()
                        + (sum_bit_col389.clone()
                            * (sum_bit_col313.clone()
                                - sum_bit_col237.clone())))
                        * M31_32.clone()))
                    + ((sum_bit_col238.clone()
                        + (sum_bit_col390.clone()
                            * (sum_bit_col314.clone() - sum_bit_col238.clone())))
                        * M31_64.clone()))
                    + ((sum_bit_col239.clone()
                        + (sum_bit_col391.clone()
                            * (sum_bit_col315.clone() - sum_bit_col239.clone())))
                        * M31_128.clone()))
                    + ((sum_bit_col240.clone()
                        + (sum_bit_col392.clone()
                            * (sum_bit_col316.clone() - sum_bit_col240.clone())))
                        * M31_256.clone()))
                    + ((sum_bit_col241.clone()
                        + (sum_bit_col393.clone()
                            * (sum_bit_col317.clone() - sum_bit_col241.clone())))
                        * M31_512.clone()))
                    + ((sum_bit_col242.clone()
                        + (sum_bit_col394.clone()
                            * (sum_bit_col318.clone() - sum_bit_col242.clone())))
                        * M31_1024.clone()))
                    + ((sum_bit_col243.clone()
                        + (sum_bit_col395.clone()
                            * (sum_bit_col319.clone() - sum_bit_col243.clone())))
                        * M31_2048.clone()))
                    + ((sum_bit_col244.clone()
                        + (sum_bit_col396.clone()
                            * (sum_bit_col320.clone() - sum_bit_col244.clone())))
                        * M31_4096.clone()))
                    + ((sum_bit_col245.clone()
                        + (sum_bit_col397.clone()
                            * (sum_bit_col321.clone() - sum_bit_col245.clone())))
                        * M31_8192.clone()))
                    + ((sum_bit_col246.clone()
                        + (sum_bit_col398.clone()
                            * (sum_bit_col322.clone() - sum_bit_col246.clone())))
                        * M31_16384.clone()))
                    + ((sum_bit_col247.clone()
                        + (sum_bit_col399.clone()
                            * (sum_bit_col323.clone() - sum_bit_col247.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_lo_3.clone())
                + input_w_3_limb_0_col22.clone())
                + (((((((((((((((((((sum_bit_col424.clone()
                    + sum_bit_col435.clone())
                    + sum_bit_col447.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col424.clone()
                            * sum_bit_col435.clone())
                            + (sum_bit_col435.clone()
                                * sum_bit_col447.clone()))
                            + (sum_bit_col447.clone()
                                * sum_bit_col424.clone()))))
                    + (((M31_4.clone() * sum_bit_col424.clone())
                        * sum_bit_col435.clone())
                        * sum_bit_col447.clone()))
                    + (((((sum_bit_col425.clone() + sum_bit_col436.clone())
                        + sum_bit_col448.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col425.clone()
                                * sum_bit_col436.clone())
                                + (sum_bit_col436.clone()
                                    * sum_bit_col448.clone()))
                                + (sum_bit_col448.clone()
                                    * sum_bit_col425.clone()))))
                        + (((M31_4.clone() * sum_bit_col425.clone())
                            * sum_bit_col436.clone())
                            * sum_bit_col448.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col426.clone() + sum_bit_col437.clone())
                        + sum_bit_col449.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col426.clone()
                                * sum_bit_col437.clone())
                                + (sum_bit_col437.clone()
                                    * sum_bit_col449.clone()))
                                + (sum_bit_col449.clone()
                                    * sum_bit_col426.clone()))))
                        + (((M31_4.clone() * sum_bit_col426.clone())
                            * sum_bit_col437.clone())
                            * sum_bit_col449.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col427.clone() + sum_bit_col441.clone())
                        + sum_bit_col450.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col427.clone()
                                * sum_bit_col441.clone())
                                + (sum_bit_col441.clone()
                                    * sum_bit_col450.clone()))
                                + (sum_bit_col450.clone()
                                    * sum_bit_col427.clone()))))
                        + (((M31_4.clone() * sum_bit_col427.clone())
                            * sum_bit_col441.clone())
                            * sum_bit_col450.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col428.clone() + sum_bit_col442.clone())
                        + sum_bit_col451.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col428.clone()
                                * sum_bit_col442.clone())
                                + (sum_bit_col442.clone()
                                    * sum_bit_col451.clone()))
                                + (sum_bit_col451.clone()
                                    * sum_bit_col428.clone()))))
                        + (((M31_4.clone() * sum_bit_col428.clone())
                            * sum_bit_col442.clone())
                            * sum_bit_col451.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col429.clone() + sum_bit_col443.clone())
                        + sum_bit_col452.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col429.clone()
                                * sum_bit_col443.clone())
                                + (sum_bit_col443.clone()
                                    * sum_bit_col452.clone()))
                                + (sum_bit_col452.clone()
                                    * sum_bit_col429.clone()))))
                        + (((M31_4.clone() * sum_bit_col429.clone())
                            * sum_bit_col443.clone())
                            * sum_bit_col452.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col430.clone() + sum_bit_col444.clone())
                        + sum_bit_col453.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col430.clone()
                                * sum_bit_col444.clone())
                                + (sum_bit_col444.clone()
                                    * sum_bit_col453.clone()))
                                + (sum_bit_col453.clone()
                                    * sum_bit_col430.clone()))))
                        + (((M31_4.clone() * sum_bit_col430.clone())
                            * sum_bit_col444.clone())
                            * sum_bit_col453.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col431.clone() + sum_bit_col445.clone())
                        + sum_bit_col454.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col431.clone()
                                * sum_bit_col445.clone())
                                + (sum_bit_col445.clone()
                                    * sum_bit_col454.clone()))
                                + (sum_bit_col454.clone()
                                    * sum_bit_col431.clone()))))
                        + (((M31_4.clone() * sum_bit_col431.clone())
                            * sum_bit_col445.clone())
                            * sum_bit_col454.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col432.clone() + sum_bit_col446.clone())
                        + sum_bit_col455.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col432.clone() * sum_bit_col446.clone())
                                + (sum_bit_col446.clone()
                                    * sum_bit_col455.clone()))
                                + (sum_bit_col455.clone()
                                    * sum_bit_col432.clone()))))
                        + (((M31_4.clone() * sum_bit_col432.clone())
                            * sum_bit_col446.clone())
                            * sum_bit_col455.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col433.clone() + sum_bit_col447.clone())
                        + sum_bit_col456.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col433.clone() * sum_bit_col447.clone())
                                + (sum_bit_col447.clone()
                                    * sum_bit_col456.clone()))
                                + (sum_bit_col456.clone() * sum_bit_col433.clone()))))
                        + (((M31_4.clone() * sum_bit_col433.clone())
                            * sum_bit_col447.clone())
                            * sum_bit_col456.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col434.clone() + sum_bit_col448.clone())
                        + sum_bit_col422.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col434.clone() * sum_bit_col448.clone())
                                + (sum_bit_col448.clone() * sum_bit_col422.clone()))
                                + (sum_bit_col422.clone() * sum_bit_col434.clone()))))
                        + (((M31_4.clone() * sum_bit_col434.clone())
                            * sum_bit_col448.clone())
                            * sum_bit_col422.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col435.clone() + sum_bit_col449.clone())
                        + sum_bit_col423.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col435.clone() * sum_bit_col449.clone())
                                + (sum_bit_col449.clone() * sum_bit_col423.clone()))
                                + (sum_bit_col423.clone() * sum_bit_col435.clone()))))
                        + (((M31_4.clone() * sum_bit_col435.clone())
                            * sum_bit_col449.clone())
                            * sum_bit_col423.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col436.clone() + sum_bit_col450.clone())
                        + sum_bit_col424.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col436.clone() * sum_bit_col450.clone())
                                + (sum_bit_col450.clone() * sum_bit_col424.clone()))
                                + (sum_bit_col424.clone() * sum_bit_col436.clone()))))
                        + (((M31_4.clone() * sum_bit_col436.clone())
                            * sum_bit_col450.clone())
                            * sum_bit_col424.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col437.clone() + sum_bit_col451.clone())
                        + sum_bit_col425.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col437.clone() * sum_bit_col451.clone())
                                + (sum_bit_col451.clone() * sum_bit_col425.clone()))
                                + (sum_bit_col425.clone() * sum_bit_col437.clone()))))
                        + (((M31_4.clone() * sum_bit_col437.clone())
                            * sum_bit_col451.clone())
                            * sum_bit_col425.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col441.clone() + sum_bit_col452.clone())
                        + sum_bit_col426.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col441.clone() * sum_bit_col452.clone())
                                + (sum_bit_col452.clone() * sum_bit_col426.clone()))
                                + (sum_bit_col426.clone() * sum_bit_col441.clone()))))
                        + (((M31_4.clone() * sum_bit_col441.clone())
                            * sum_bit_col452.clone())
                            * sum_bit_col426.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col442.clone() + sum_bit_col453.clone())
                        + sum_bit_col427.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col442.clone() * sum_bit_col453.clone())
                                + (sum_bit_col453.clone() * sum_bit_col427.clone()))
                                + (sum_bit_col427.clone() * sum_bit_col442.clone()))))
                        + (((M31_4.clone() * sum_bit_col442.clone())
                            * sum_bit_col453.clone())
                            * sum_bit_col427.clone()))
                        * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col422.clone()
                    * sum_bit_col346.clone())
                    + (sum_bit_col346.clone() * sum_bit_col270.clone()))
                    + (sum_bit_col270.clone() * sum_bit_col422.clone()))
                    - (((M31_2.clone() * sum_bit_col422.clone())
                        * sum_bit_col346.clone())
                        * sum_bit_col270.clone()))
                    + (((((sum_bit_col423.clone() * sum_bit_col347.clone())
                        + (sum_bit_col347.clone() * sum_bit_col271.clone()))
                        + (sum_bit_col271.clone() * sum_bit_col423.clone()))
                        - (((M31_2.clone() * sum_bit_col423.clone())
                            * sum_bit_col347.clone())
                            * sum_bit_col271.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col424.clone() * sum_bit_col348.clone())
                        + (sum_bit_col348.clone() * sum_bit_col272.clone()))
                        + (sum_bit_col272.clone() * sum_bit_col424.clone()))
                        - (((M31_2.clone() * sum_bit_col424.clone())
                            * sum_bit_col348.clone())
                            * sum_bit_col272.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col425.clone() * sum_bit_col349.clone())
                        + (sum_bit_col349.clone() * sum_bit_col273.clone()))
                        + (sum_bit_col273.clone() * sum_bit_col425.clone()))
                        - (((M31_2.clone() * sum_bit_col425.clone())
                            * sum_bit_col349.clone())
                            * sum_bit_col273.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col426.clone() * sum_bit_col350.clone())
                        + (sum_bit_col350.clone() * sum_bit_col274.clone()))
                        + (sum_bit_col274.clone() * sum_bit_col426.clone()))
                        - (((M31_2.clone() * sum_bit_col426.clone())
                            * sum_bit_col350.clone())
                            * sum_bit_col274.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col427.clone() * sum_bit_col351.clone())
                        + (sum_bit_col351.clone() * sum_bit_col275.clone()))
                        + (sum_bit_col275.clone() * sum_bit_col427.clone()))
                        - (((M31_2.clone() * sum_bit_col427.clone())
                            * sum_bit_col351.clone())
                            * sum_bit_col275.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col428.clone() * sum_bit_col352.clone())
                        + (sum_bit_col352.clone() * sum_bit_col276.clone()))
                        + (sum_bit_col276.clone() * sum_bit_col428.clone()))
                        - (((M31_2.clone() * sum_bit_col428.clone())
                            * sum_bit_col352.clone())
                            * sum_bit_col276.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col429.clone() * sum_bit_col353.clone())
                        + (sum_bit_col353.clone() * sum_bit_col277.clone()))
                        + (sum_bit_col277.clone() * sum_bit_col429.clone()))
                        - (((M31_2.clone() * sum_bit_col429.clone())
                            * sum_bit_col353.clone())
                            * sum_bit_col277.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col430.clone() * sum_bit_col354.clone())
                        + (sum_bit_col354.clone() * sum_bit_col278.clone()))
                        + (sum_bit_col278.clone() * sum_bit_col430.clone()))
                        - (((M31_2.clone() * sum_bit_col430.clone())
                            * sum_bit_col354.clone())
                            * sum_bit_col278.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col431.clone() * sum_bit_col355.clone())
                        + (sum_bit_col355.clone() * sum_bit_col279.clone()))
                        + (sum_bit_col279.clone() * sum_bit_col431.clone()))
                        - (((M31_2.clone() * sum_bit_col431.clone())
                            * sum_bit_col355.clone())
                            * sum_bit_col279.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col432.clone() * sum_bit_col356.clone())
                        + (sum_bit_col356.clone() * sum_bit_col280.clone()))
                        + (sum_bit_col280.clone() * sum_bit_col432.clone()))
                        - (((M31_2.clone() * sum_bit_col432.clone())
                            * sum_bit_col356.clone())
                            * sum_bit_col280.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col433.clone() * sum_bit_col357.clone())
                        + (sum_bit_col357.clone() * sum_bit_col281.clone()))
                        + (sum_bit_col281.clone() * sum_bit_col433.clone()))
                        - (((M31_2.clone() * sum_bit_col433.clone())
                            * sum_bit_col357.clone())
                            * sum_bit_col281.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col434.clone() * sum_bit_col358.clone())
                        + (sum_bit_col358.clone() * sum_bit_col282.clone()))
                        + (sum_bit_col282.clone() * sum_bit_col434.clone()))
                        - (((M31_2.clone() * sum_bit_col434.clone())
                            * sum_bit_col358.clone())
                            * sum_bit_col282.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col435.clone() * sum_bit_col359.clone())
                        + (sum_bit_col359.clone() * sum_bit_col283.clone()))
                        + (sum_bit_col283.clone() * sum_bit_col435.clone()))
                        - (((M31_2.clone() * sum_bit_col435.clone())
                            * sum_bit_col359.clone())
                            * sum_bit_col283.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col436.clone() * sum_bit_col360.clone())
                        + (sum_bit_col360.clone() * sum_bit_col284.clone()))
                        + (sum_bit_col284.clone() * sum_bit_col436.clone()))
                        - (((M31_2.clone() * sum_bit_col436.clone())
                            * sum_bit_col360.clone())
                            * sum_bit_col284.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col437.clone() * sum_bit_col361.clone())
                        + (sum_bit_col361.clone() * sum_bit_col285.clone()))
                        + (sum_bit_col285.clone() * sum_bit_col437.clone()))
                        - (((M31_2.clone() * sum_bit_col437.clone())
                            * sum_bit_col361.clone())
                            * sum_bit_col285.clone()))
                        * M31_32768.clone())))
                - (((((((((((((((sum_bit_col498.clone()
                    + (sum_bit_col499.clone() * M31_2.clone()))
                    + (sum_bit_col500.clone() * M31_4.clone()))
                    + (sum_bit_col501.clone() * M31_8.clone()))
                    + (sum_bit_col502.clone() * M31_16.clone()))
                    + (sum_bit_col503.clone() * M31_32.clone()))
                    + (sum_bit_col504.clone() * M31_64.clone()))
                    + (sum_bit_col505.clone() * M31_128.clone()))
                    + (sum_bit_col506.clone() * M31_256.clone()))
                    + (sum_bit_col507.clone() * M31_512.clone()))
                    + (sum_bit_col508.clone() * M31_1024.clone()))
                    + (sum_bit_col509.clone() * M31_2048.clone()))
                    + (sum_bit_col510.clone() * M31_4096.clone()))
                    + (sum_bit_col511.clone() * M31_8192.clone()))
                    + (sum_bit_col512.clone() * M31_16384.clone()))
                    + (sum_bit_col513.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_lo_bit_col514.clone()
                        + (carry_lo_bit_col515.clone() * M31_2.clone()))
                        + (carry_lo_bit_col516.clone() * M31_4.clone())))),
        );
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col517.clone() * (sum_bit_col517.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col518.clone() * (sum_bit_col518.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col519.clone() * (sum_bit_col519.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col520.clone() * (sum_bit_col520.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col521.clone() * (sum_bit_col521.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col522.clone() * (sum_bit_col522.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col523.clone() * (sum_bit_col523.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col524.clone() * (sum_bit_col524.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col525.clone() * (sum_bit_col525.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col526.clone() * (sum_bit_col526.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col527.clone() * (sum_bit_col527.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col528.clone() * (sum_bit_col528.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col529.clone() * (sum_bit_col529.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col530.clone() * (sum_bit_col530.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col531.clone() * (sum_bit_col531.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint((sum_bit_col532.clone() * (sum_bit_col532.clone() - M31_1.clone())));
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col533.clone() * (carry_hi_bit_col533.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col534.clone() * (carry_hi_bit_col534.clone() - M31_1.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col535.clone() * (carry_hi_bit_col535.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            ((((((((((((((((((((((((sha256_bit_col152.clone()
                + (sha256_bit_col153.clone() * M31_2.clone()))
                + (sha256_bit_col154.clone() * M31_4.clone()))
                + (sha256_bit_col155.clone() * M31_8.clone()))
                + (sha256_bit_col156.clone() * M31_16.clone()))
                + (sha256_bit_col157.clone() * M31_32.clone()))
                + (sha256_bit_col158.clone() * M31_64.clone()))
                + (sha256_bit_col159.clone() * M31_128.clone()))
                + (sha256_bit_col160.clone() * M31_256.clone()))
                + (sha256_bit_col161.clone() * M31_512.clone()))
                + (sha256_bit_col162.clone() * M31_1024.clone()))
                + (sha256_bit_col163.clone() * M31_2048.clone()))
                + (sha256_bit_col164.clone() * M31_4096.clone()))
                + (sha256_bit_col165.clone() * M31_8192.clone()))
                + (sha256_bit_col166.clone() * M31_16384.clone()))
                + (sha256_bit_col167.clone() * M31_32768.clone()))
                + (((((((((((((((((((sum_bit_col409.clone()
                    + sum_bit_col414.clone())
                    + sum_bit_col393.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col409.clone()
                            * sum_bit_col414.clone())
                            + (sum_bit_col414.clone()
                                * sum_bit_col393.clone()))
                            + (sum_bit_col393.clone()
                                * sum_bit_col409.clone()))))
                    + (((M31_4.clone() * sum_bit_col409.clone())
                        * sum_bit_col414.clone())
                        * sum_bit_col393.clone()))
                    + (((((sum_bit_col410.clone()
                        + sum_bit_col415.clone())
                        + sum_bit_col394.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col410.clone()
                                * sum_bit_col415.clone())
                                + (sum_bit_col415.clone()
                                    * sum_bit_col394.clone()))
                                + (sum_bit_col394.clone()
                                    * sum_bit_col410.clone()))))
                        + (((M31_4.clone() * sum_bit_col410.clone())
                            * sum_bit_col415.clone())
                            * sum_bit_col394.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col411.clone()
                        + sum_bit_col416.clone())
                        + sum_bit_col395.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col411.clone()
                                * sum_bit_col416.clone())
                                + (sum_bit_col416.clone()
                                    * sum_bit_col395.clone()))
                                + (sum_bit_col395.clone()
                                    * sum_bit_col411.clone()))))
                        + (((M31_4.clone() * sum_bit_col411.clone())
                            * sum_bit_col416.clone())
                            * sum_bit_col395.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col412.clone()
                        + sum_bit_col417.clone())
                        + sum_bit_col396.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col412.clone()
                                * sum_bit_col417.clone())
                                + (sum_bit_col417.clone()
                                    * sum_bit_col396.clone()))
                                + (sum_bit_col396.clone()
                                    * sum_bit_col412.clone()))))
                        + (((M31_4.clone() * sum_bit_col412.clone())
                            * sum_bit_col417.clone())
                            * sum_bit_col396.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col413.clone()
                        + sum_bit_col418.clone())
                        + sum_bit_col397.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col413.clone()
                                * sum_bit_col418.clone())
                                + (sum_bit_col418.clone()
                                    * sum_bit_col397.clone()))
                                + (sum_bit_col397.clone()
                                    * sum_bit_col413.clone()))))
                        + (((M31_4.clone() * sum_bit_col413.clone())
                            * sum_bit_col418.clone())
                            * sum_bit_col397.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col414.clone() + sum_bit_col384.clone())
                        + sum_bit_col398.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col414.clone()
                                * sum_bit_col384.clone())
                                + (sum_bit_col384.clone()
                                    * sum_bit_col398.clone()))
                                + (sum_bit_col398.clone()
                                    * sum_bit_col414.clone()))))
                        + (((M31_4.clone() * sum_bit_col414.clone())
                            * sum_bit_col384.clone())
                            * sum_bit_col398.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col415.clone() + sum_bit_col385.clone())
                        + sum_bit_col399.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col415.clone()
                                * sum_bit_col385.clone())
                                + (sum_bit_col385.clone()
                                    * sum_bit_col399.clone()))
                                + (sum_bit_col399.clone()
                                    * sum_bit_col415.clone()))))
                        + (((M31_4.clone() * sum_bit_col415.clone())
                            * sum_bit_col385.clone())
                            * sum_bit_col399.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col416.clone() + sum_bit_col386.clone())
                        + sum_bit_col403.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col416.clone()
                                * sum_bit_col386.clone())
                                + (sum_bit_col386.clone()
                                    * sum_bit_col403.clone()))
                                + (sum_bit_col403.clone()
                                    * sum_bit_col416.clone()))))
                        + (((M31_4.clone() * sum_bit_col416.clone())
                            * sum_bit_col386.clone())
                            * sum_bit_col403.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col417.clone() + sum_bit_col387.clone())
                        + sum_bit_col404.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col417.clone()
                                * sum_bit_col387.clone())
                                + (sum_bit_col387.clone()
                                    * sum_bit_col404.clone()))
                                + (sum_bit_col404.clone()
                                    * sum_bit_col417.clone()))))
                        + (((M31_4.clone() * sum_bit_col417.clone())
                            * sum_bit_col387.clone())
                            * sum_bit_col404.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col418.clone() + sum_bit_col388.clone())
                        + sum_bit_col405.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col418.clone()
                                * sum_bit_col388.clone())
                                + (sum_bit_col388.clone()
                                    * sum_bit_col405.clone()))
                                + (sum_bit_col405.clone()
                                    * sum_bit_col418.clone()))))
                        + (((M31_4.clone() * sum_bit_col418.clone())
                            * sum_bit_col388.clone())
                            * sum_bit_col405.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col384.clone() + sum_bit_col389.clone())
                        + sum_bit_col406.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col384.clone()
                                * sum_bit_col389.clone())
                                + (sum_bit_col389.clone()
                                    * sum_bit_col406.clone()))
                                + (sum_bit_col406.clone()
                                    * sum_bit_col384.clone()))))
                        + (((M31_4.clone() * sum_bit_col384.clone())
                            * sum_bit_col389.clone())
                            * sum_bit_col406.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col385.clone() + sum_bit_col390.clone())
                        + sum_bit_col407.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col385.clone()
                                * sum_bit_col390.clone())
                                + (sum_bit_col390.clone()
                                    * sum_bit_col407.clone()))
                                + (sum_bit_col407.clone()
                                    * sum_bit_col385.clone()))))
                        + (((M31_4.clone() * sum_bit_col385.clone())
                            * sum_bit_col390.clone())
                            * sum_bit_col407.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col386.clone() + sum_bit_col391.clone())
                        + sum_bit_col408.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col386.clone()
                                * sum_bit_col391.clone())
                                + (sum_bit_col391.clone()
                                    * sum_bit_col408.clone()))
                                + (sum_bit_col408.clone()
                                    * sum_bit_col386.clone()))))
                        + (((M31_4.clone() * sum_bit_col386.clone())
                            * sum_bit_col391.clone())
                            * sum_bit_col408.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col387.clone() + sum_bit_col392.clone())
                        + sum_bit_col409.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col387.clone() * sum_bit_col392.clone())
                                + (sum_bit_col392.clone()
                                    * sum_bit_col409.clone()))
                                + (sum_bit_col409.clone()
                                    * sum_bit_col387.clone()))))
                        + (((M31_4.clone() * sum_bit_col387.clone())
                            * sum_bit_col392.clone())
                            * sum_bit_col409.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col388.clone() + sum_bit_col393.clone())
                        + sum_bit_col410.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col388.clone() * sum_bit_col393.clone())
                                + (sum_bit_col393.clone()
                                    * sum_bit_col410.clone()))
                                + (sum_bit_col410.clone() * sum_bit_col388.clone()))))
                        + (((M31_4.clone() * sum_bit_col388.clone())
                            * sum_bit_col393.clone())
                            * sum_bit_col410.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col389.clone() + sum_bit_col394.clone())
                        + sum_bit_col411.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col389.clone() * sum_bit_col394.clone())
                                + (sum_bit_col394.clone() * sum_bit_col411.clone()))
                                + (sum_bit_col411.clone() * sum_bit_col389.clone()))))
                        + (((M31_4.clone() * sum_bit_col389.clone())
                            * sum_bit_col394.clone())
                            * sum_bit_col411.clone()))
                        * M31_32768.clone())))
                + ((((((((((((((((sum_bit_col251.clone()
                    + (sum_bit_col403.clone()
                        * (sum_bit_col327.clone()
                            - sum_bit_col251.clone())))
                    + ((sum_bit_col252.clone()
                        + (sum_bit_col404.clone()
                            * (sum_bit_col328.clone()
                                - sum_bit_col252.clone())))
                        * M31_2.clone()))
                    + ((sum_bit_col253.clone()
                        + (sum_bit_col405.clone()
                            * (sum_bit_col329.clone()
                                - sum_bit_col253.clone())))
                        * M31_4.clone()))
                    + ((sum_bit_col254.clone()
                        + (sum_bit_col406.clone()
                            * (sum_bit_col330.clone()
                                - sum_bit_col254.clone())))
                        * M31_8.clone()))
                    + ((sum_bit_col255.clone()
                        + (sum_bit_col407.clone()
                            * (sum_bit_col331.clone()
                                - sum_bit_col255.clone())))
                        * M31_16.clone()))
                    + ((sum_bit_col256.clone()
                        + (sum_bit_col408.clone()
                            * (sum_bit_col332.clone()
                                - sum_bit_col256.clone())))
                        * M31_32.clone()))
                    + ((sum_bit_col257.clone()
                        + (sum_bit_col409.clone()
                            * (sum_bit_col333.clone()
                                - sum_bit_col257.clone())))
                        * M31_64.clone()))
                    + ((sum_bit_col258.clone()
                        + (sum_bit_col410.clone()
                            * (sum_bit_col334.clone() - sum_bit_col258.clone())))
                        * M31_128.clone()))
                    + ((sum_bit_col259.clone()
                        + (sum_bit_col411.clone()
                            * (sum_bit_col335.clone() - sum_bit_col259.clone())))
                        * M31_256.clone()))
                    + ((sum_bit_col260.clone()
                        + (sum_bit_col412.clone()
                            * (sum_bit_col336.clone() - sum_bit_col260.clone())))
                        * M31_512.clone()))
                    + ((sum_bit_col261.clone()
                        + (sum_bit_col413.clone()
                            * (sum_bit_col337.clone() - sum_bit_col261.clone())))
                        * M31_1024.clone()))
                    + ((sum_bit_col262.clone()
                        + (sum_bit_col414.clone()
                            * (sum_bit_col338.clone() - sum_bit_col262.clone())))
                        * M31_2048.clone()))
                    + ((sum_bit_col263.clone()
                        + (sum_bit_col415.clone()
                            * (sum_bit_col339.clone() - sum_bit_col263.clone())))
                        * M31_4096.clone()))
                    + ((sum_bit_col264.clone()
                        + (sum_bit_col416.clone()
                            * (sum_bit_col340.clone() - sum_bit_col264.clone())))
                        * M31_8192.clone()))
                    + ((sum_bit_col265.clone()
                        + (sum_bit_col417.clone()
                            * (sum_bit_col341.clone() - sum_bit_col265.clone())))
                        * M31_16384.clone()))
                    + ((sum_bit_col266.clone()
                        + (sum_bit_col418.clone()
                            * (sum_bit_col342.clone() - sum_bit_col266.clone())))
                        * M31_32768.clone())))
                + sha256_rounds_k_hi_3.clone())
                + input_w_3_limb_1_col23.clone())
                + (((((((((((((((((((sum_bit_col443.clone()
                    + sum_bit_col454.clone())
                    + sum_bit_col428.clone())
                    - (M31_2.clone()
                        * (((sum_bit_col443.clone()
                            * sum_bit_col454.clone())
                            + (sum_bit_col454.clone()
                                * sum_bit_col428.clone()))
                            + (sum_bit_col428.clone()
                                * sum_bit_col443.clone()))))
                    + (((M31_4.clone() * sum_bit_col443.clone())
                        * sum_bit_col454.clone())
                        * sum_bit_col428.clone()))
                    + (((((sum_bit_col444.clone() + sum_bit_col455.clone())
                        + sum_bit_col429.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col444.clone()
                                * sum_bit_col455.clone())
                                + (sum_bit_col455.clone()
                                    * sum_bit_col429.clone()))
                                + (sum_bit_col429.clone()
                                    * sum_bit_col444.clone()))))
                        + (((M31_4.clone() * sum_bit_col444.clone())
                            * sum_bit_col455.clone())
                            * sum_bit_col429.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col445.clone() + sum_bit_col456.clone())
                        + sum_bit_col430.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col445.clone()
                                * sum_bit_col456.clone())
                                + (sum_bit_col456.clone()
                                    * sum_bit_col430.clone()))
                                + (sum_bit_col430.clone()
                                    * sum_bit_col445.clone()))))
                        + (((M31_4.clone() * sum_bit_col445.clone())
                            * sum_bit_col456.clone())
                            * sum_bit_col430.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col446.clone() + sum_bit_col422.clone())
                        + sum_bit_col431.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col446.clone()
                                * sum_bit_col422.clone())
                                + (sum_bit_col422.clone()
                                    * sum_bit_col431.clone()))
                                + (sum_bit_col431.clone()
                                    * sum_bit_col446.clone()))))
                        + (((M31_4.clone() * sum_bit_col446.clone())
                            * sum_bit_col422.clone())
                            * sum_bit_col431.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col447.clone() + sum_bit_col423.clone())
                        + sum_bit_col432.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col447.clone()
                                * sum_bit_col423.clone())
                                + (sum_bit_col423.clone()
                                    * sum_bit_col432.clone()))
                                + (sum_bit_col432.clone()
                                    * sum_bit_col447.clone()))))
                        + (((M31_4.clone() * sum_bit_col447.clone())
                            * sum_bit_col423.clone())
                            * sum_bit_col432.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col448.clone() + sum_bit_col424.clone())
                        + sum_bit_col433.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col448.clone()
                                * sum_bit_col424.clone())
                                + (sum_bit_col424.clone()
                                    * sum_bit_col433.clone()))
                                + (sum_bit_col433.clone()
                                    * sum_bit_col448.clone()))))
                        + (((M31_4.clone() * sum_bit_col448.clone())
                            * sum_bit_col424.clone())
                            * sum_bit_col433.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col449.clone() + sum_bit_col425.clone())
                        + sum_bit_col434.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col449.clone()
                                * sum_bit_col425.clone())
                                + (sum_bit_col425.clone()
                                    * sum_bit_col434.clone()))
                                + (sum_bit_col434.clone()
                                    * sum_bit_col449.clone()))))
                        + (((M31_4.clone() * sum_bit_col449.clone())
                            * sum_bit_col425.clone())
                            * sum_bit_col434.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col450.clone() + sum_bit_col426.clone())
                        + sum_bit_col435.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col450.clone()
                                * sum_bit_col426.clone())
                                + (sum_bit_col426.clone()
                                    * sum_bit_col435.clone()))
                                + (sum_bit_col435.clone()
                                    * sum_bit_col450.clone()))))
                        + (((M31_4.clone() * sum_bit_col450.clone())
                            * sum_bit_col426.clone())
                            * sum_bit_col435.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col451.clone() + sum_bit_col427.clone())
                        + sum_bit_col436.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col451.clone()
                                * sum_bit_col427.clone())
                                + (sum_bit_col427.clone()
                                    * sum_bit_col436.clone()))
                                + (sum_bit_col436.clone()
                                    * sum_bit_col451.clone()))))
                        + (((M31_4.clone() * sum_bit_col451.clone())
                            * sum_bit_col427.clone())
                            * sum_bit_col436.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col452.clone() + sum_bit_col428.clone())
                        + sum_bit_col437.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col452.clone() * sum_bit_col428.clone())
                                + (sum_bit_col428.clone()
                                    * sum_bit_col437.clone()))
                                + (sum_bit_col437.clone()
                                    * sum_bit_col452.clone()))))
                        + (((M31_4.clone() * sum_bit_col452.clone())
                            * sum_bit_col428.clone())
                            * sum_bit_col437.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col453.clone() + sum_bit_col429.clone())
                        + sum_bit_col441.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col453.clone() * sum_bit_col429.clone())
                                + (sum_bit_col429.clone()
                                    * sum_bit_col441.clone()))
                                + (sum_bit_col441.clone() * sum_bit_col453.clone()))))
                        + (((M31_4.clone() * sum_bit_col453.clone())
                            * sum_bit_col429.clone())
                            * sum_bit_col441.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col454.clone() + sum_bit_col430.clone())
                        + sum_bit_col442.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col454.clone() * sum_bit_col430.clone())
                                + (sum_bit_col430.clone() * sum_bit_col442.clone()))
                                + (sum_bit_col442.clone() * sum_bit_col454.clone()))))
                        + (((M31_4.clone() * sum_bit_col454.clone())
                            * sum_bit_col430.clone())
                            * sum_bit_col442.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col455.clone() + sum_bit_col431.clone())
                        + sum_bit_col443.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col455.clone() * sum_bit_col431.clone())
                                + (sum_bit_col431.clone() * sum_bit_col443.clone()))
                                + (sum_bit_col443.clone() * sum_bit_col455.clone()))))
                        + (((M31_4.clone() * sum_bit_col455.clone())
                            * sum_bit_col431.clone())
                            * sum_bit_col443.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col456.clone() + sum_bit_col432.clone())
                        + sum_bit_col444.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col456.clone() * sum_bit_col432.clone())
                                + (sum_bit_col432.clone() * sum_bit_col444.clone()))
                                + (sum_bit_col444.clone() * sum_bit_col456.clone()))))
                        + (((M31_4.clone() * sum_bit_col456.clone())
                            * sum_bit_col432.clone())
                            * sum_bit_col444.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col422.clone() + sum_bit_col433.clone())
                        + sum_bit_col445.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col422.clone() * sum_bit_col433.clone())
                                + (sum_bit_col433.clone() * sum_bit_col445.clone()))
                                + (sum_bit_col445.clone() * sum_bit_col422.clone()))))
                        + (((M31_4.clone() * sum_bit_col422.clone())
                            * sum_bit_col433.clone())
                            * sum_bit_col445.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col423.clone() + sum_bit_col434.clone())
                        + sum_bit_col446.clone())
                        - (M31_2.clone()
                            * (((sum_bit_col423.clone() * sum_bit_col434.clone())
                                + (sum_bit_col434.clone() * sum_bit_col446.clone()))
                                + (sum_bit_col446.clone() * sum_bit_col423.clone()))))
                        + (((M31_4.clone() * sum_bit_col423.clone())
                            * sum_bit_col434.clone())
                            * sum_bit_col446.clone()))
                        * M31_32768.clone())))
                + (((((((((((((((((((sum_bit_col441.clone()
                    * sum_bit_col365.clone())
                    + (sum_bit_col365.clone() * sum_bit_col289.clone()))
                    + (sum_bit_col289.clone() * sum_bit_col441.clone()))
                    - (((M31_2.clone() * sum_bit_col441.clone())
                        * sum_bit_col365.clone())
                        * sum_bit_col289.clone()))
                    + (((((sum_bit_col442.clone() * sum_bit_col366.clone())
                        + (sum_bit_col366.clone() * sum_bit_col290.clone()))
                        + (sum_bit_col290.clone() * sum_bit_col442.clone()))
                        - (((M31_2.clone() * sum_bit_col442.clone())
                            * sum_bit_col366.clone())
                            * sum_bit_col290.clone()))
                        * M31_2.clone()))
                    + (((((sum_bit_col443.clone() * sum_bit_col367.clone())
                        + (sum_bit_col367.clone() * sum_bit_col291.clone()))
                        + (sum_bit_col291.clone() * sum_bit_col443.clone()))
                        - (((M31_2.clone() * sum_bit_col443.clone())
                            * sum_bit_col367.clone())
                            * sum_bit_col291.clone()))
                        * M31_4.clone()))
                    + (((((sum_bit_col444.clone() * sum_bit_col368.clone())
                        + (sum_bit_col368.clone() * sum_bit_col292.clone()))
                        + (sum_bit_col292.clone() * sum_bit_col444.clone()))
                        - (((M31_2.clone() * sum_bit_col444.clone())
                            * sum_bit_col368.clone())
                            * sum_bit_col292.clone()))
                        * M31_8.clone()))
                    + (((((sum_bit_col445.clone() * sum_bit_col369.clone())
                        + (sum_bit_col369.clone() * sum_bit_col293.clone()))
                        + (sum_bit_col293.clone() * sum_bit_col445.clone()))
                        - (((M31_2.clone() * sum_bit_col445.clone())
                            * sum_bit_col369.clone())
                            * sum_bit_col293.clone()))
                        * M31_16.clone()))
                    + (((((sum_bit_col446.clone() * sum_bit_col370.clone())
                        + (sum_bit_col370.clone() * sum_bit_col294.clone()))
                        + (sum_bit_col294.clone() * sum_bit_col446.clone()))
                        - (((M31_2.clone() * sum_bit_col446.clone())
                            * sum_bit_col370.clone())
                            * sum_bit_col294.clone()))
                        * M31_32.clone()))
                    + (((((sum_bit_col447.clone() * sum_bit_col371.clone())
                        + (sum_bit_col371.clone() * sum_bit_col295.clone()))
                        + (sum_bit_col295.clone() * sum_bit_col447.clone()))
                        - (((M31_2.clone() * sum_bit_col447.clone())
                            * sum_bit_col371.clone())
                            * sum_bit_col295.clone()))
                        * M31_64.clone()))
                    + (((((sum_bit_col448.clone() * sum_bit_col372.clone())
                        + (sum_bit_col372.clone() * sum_bit_col296.clone()))
                        + (sum_bit_col296.clone() * sum_bit_col448.clone()))
                        - (((M31_2.clone() * sum_bit_col448.clone())
                            * sum_bit_col372.clone())
                            * sum_bit_col296.clone()))
                        * M31_128.clone()))
                    + (((((sum_bit_col449.clone() * sum_bit_col373.clone())
                        + (sum_bit_col373.clone() * sum_bit_col297.clone()))
                        + (sum_bit_col297.clone() * sum_bit_col449.clone()))
                        - (((M31_2.clone() * sum_bit_col449.clone())
                            * sum_bit_col373.clone())
                            * sum_bit_col297.clone()))
                        * M31_256.clone()))
                    + (((((sum_bit_col450.clone() * sum_bit_col374.clone())
                        + (sum_bit_col374.clone() * sum_bit_col298.clone()))
                        + (sum_bit_col298.clone() * sum_bit_col450.clone()))
                        - (((M31_2.clone() * sum_bit_col450.clone())
                            * sum_bit_col374.clone())
                            * sum_bit_col298.clone()))
                        * M31_512.clone()))
                    + (((((sum_bit_col451.clone() * sum_bit_col375.clone())
                        + (sum_bit_col375.clone() * sum_bit_col299.clone()))
                        + (sum_bit_col299.clone() * sum_bit_col451.clone()))
                        - (((M31_2.clone() * sum_bit_col451.clone())
                            * sum_bit_col375.clone())
                            * sum_bit_col299.clone()))
                        * M31_1024.clone()))
                    + (((((sum_bit_col452.clone() * sum_bit_col376.clone())
                        + (sum_bit_col376.clone() * sum_bit_col300.clone()))
                        + (sum_bit_col300.clone() * sum_bit_col452.clone()))
                        - (((M31_2.clone() * sum_bit_col452.clone())
                            * sum_bit_col376.clone())
                            * sum_bit_col300.clone()))
                        * M31_2048.clone()))
                    + (((((sum_bit_col453.clone() * sum_bit_col377.clone())
                        + (sum_bit_col377.clone() * sum_bit_col301.clone()))
                        + (sum_bit_col301.clone() * sum_bit_col453.clone()))
                        - (((M31_2.clone() * sum_bit_col453.clone())
                            * sum_bit_col377.clone())
                            * sum_bit_col301.clone()))
                        * M31_4096.clone()))
                    + (((((sum_bit_col454.clone() * sum_bit_col378.clone())
                        + (sum_bit_col378.clone() * sum_bit_col302.clone()))
                        + (sum_bit_col302.clone() * sum_bit_col454.clone()))
                        - (((M31_2.clone() * sum_bit_col454.clone())
                            * sum_bit_col378.clone())
                            * sum_bit_col302.clone()))
                        * M31_8192.clone()))
                    + (((((sum_bit_col455.clone() * sum_bit_col379.clone())
                        + (sum_bit_col379.clone() * sum_bit_col303.clone()))
                        + (sum_bit_col303.clone() * sum_bit_col455.clone()))
                        - (((M31_2.clone() * sum_bit_col455.clone())
                            * sum_bit_col379.clone())
                            * sum_bit_col303.clone()))
                        * M31_16384.clone()))
                    + (((((sum_bit_col456.clone() * sum_bit_col380.clone())
                        + (sum_bit_col380.clone() * sum_bit_col304.clone()))
                        + (sum_bit_col304.clone() * sum_bit_col456.clone()))
                        - (((M31_2.clone() * sum_bit_col456.clone())
                            * sum_bit_col380.clone())
                            * sum_bit_col304.clone()))
                        * M31_32768.clone())))
                + ((carry_lo_bit_col514.clone()
                    + (carry_lo_bit_col515.clone() * M31_2.clone()))
                    + (carry_lo_bit_col516.clone() * M31_4.clone())))
                - (((((((((((((((sum_bit_col517.clone()
                    + (sum_bit_col518.clone() * M31_2.clone()))
                    + (sum_bit_col519.clone() * M31_4.clone()))
                    + (sum_bit_col520.clone() * M31_8.clone()))
                    + (sum_bit_col521.clone() * M31_16.clone()))
                    + (sum_bit_col522.clone() * M31_32.clone()))
                    + (sum_bit_col523.clone() * M31_64.clone()))
                    + (sum_bit_col524.clone() * M31_128.clone()))
                    + (sum_bit_col525.clone() * M31_256.clone()))
                    + (sum_bit_col526.clone() * M31_512.clone()))
                    + (sum_bit_col527.clone() * M31_1024.clone()))
                    + (sum_bit_col528.clone() * M31_2048.clone()))
                    + (sum_bit_col529.clone() * M31_4096.clone()))
                    + (sum_bit_col530.clone() * M31_8192.clone()))
                    + (sum_bit_col531.clone() * M31_16384.clone()))
                    + (sum_bit_col532.clone() * M31_32768.clone())))
                - (M31_65536.clone()
                    * ((carry_hi_bit_col533.clone()
                        + (carry_hi_bit_col534.clone() * M31_2.clone()))
                        + (carry_hi_bit_col535.clone() * M31_4.clone())))),
        );
        // state_out low limb.
        eval.add_constraint(
            (input_state_out_0_limb_0_col24.clone()
                - (((((((((((((((sum_bit_col498.clone()
                    + (sum_bit_col499.clone() * M31_2.clone()))
                    + (sum_bit_col500.clone() * M31_4.clone()))
                    + (sum_bit_col501.clone() * M31_8.clone()))
                    + (sum_bit_col502.clone() * M31_16.clone()))
                    + (sum_bit_col503.clone() * M31_32.clone()))
                    + (sum_bit_col504.clone() * M31_64.clone()))
                    + (sum_bit_col505.clone() * M31_128.clone()))
                    + (sum_bit_col506.clone() * M31_256.clone()))
                    + (sum_bit_col507.clone() * M31_512.clone()))
                    + (sum_bit_col508.clone() * M31_1024.clone()))
                    + (sum_bit_col509.clone() * M31_2048.clone()))
                    + (sum_bit_col510.clone() * M31_4096.clone()))
                    + (sum_bit_col511.clone() * M31_8192.clone()))
                    + (sum_bit_col512.clone() * M31_16384.clone()))
                    + (sum_bit_col513.clone() * M31_32768.clone()))),
        );
        // state_out high limb.
        eval.add_constraint(
            (input_state_out_0_limb_1_col25.clone()
                - (((((((((((((((sum_bit_col517.clone()
                    + (sum_bit_col518.clone() * M31_2.clone()))
                    + (sum_bit_col519.clone() * M31_4.clone()))
                    + (sum_bit_col520.clone() * M31_8.clone()))
                    + (sum_bit_col521.clone() * M31_16.clone()))
                    + (sum_bit_col522.clone() * M31_32.clone()))
                    + (sum_bit_col523.clone() * M31_64.clone()))
                    + (sum_bit_col524.clone() * M31_128.clone()))
                    + (sum_bit_col525.clone() * M31_256.clone()))
                    + (sum_bit_col526.clone() * M31_512.clone()))
                    + (sum_bit_col527.clone() * M31_1024.clone()))
                    + (sum_bit_col528.clone() * M31_2048.clone()))
                    + (sum_bit_col529.clone() * M31_4096.clone()))
                    + (sum_bit_col530.clone() * M31_8192.clone()))
                    + (sum_bit_col531.clone() * M31_16384.clone()))
                    + (sum_bit_col532.clone() * M31_32768.clone()))),
        );
        // state_out low limb.
        eval.add_constraint(
            (input_state_out_1_limb_0_col26.clone()
                - (((((((((((((((sum_bit_col422.clone()
                    + (sum_bit_col423.clone() * M31_2.clone()))
                    + (sum_bit_col424.clone() * M31_4.clone()))
                    + (sum_bit_col425.clone() * M31_8.clone()))
                    + (sum_bit_col426.clone() * M31_16.clone()))
                    + (sum_bit_col427.clone() * M31_32.clone()))
                    + (sum_bit_col428.clone() * M31_64.clone()))
                    + (sum_bit_col429.clone() * M31_128.clone()))
                    + (sum_bit_col430.clone() * M31_256.clone()))
                    + (sum_bit_col431.clone() * M31_512.clone()))
                    + (sum_bit_col432.clone() * M31_1024.clone()))
                    + (sum_bit_col433.clone() * M31_2048.clone()))
                    + (sum_bit_col434.clone() * M31_4096.clone()))
                    + (sum_bit_col435.clone() * M31_8192.clone()))
                    + (sum_bit_col436.clone() * M31_16384.clone()))
                    + (sum_bit_col437.clone() * M31_32768.clone()))),
        );
        // state_out high limb.
        eval.add_constraint(
            (input_state_out_1_limb_1_col27.clone()
                - (((((((((((((((sum_bit_col441.clone()
                    + (sum_bit_col442.clone() * M31_2.clone()))
                    + (sum_bit_col443.clone() * M31_4.clone()))
                    + (sum_bit_col444.clone() * M31_8.clone()))
                    + (sum_bit_col445.clone() * M31_16.clone()))
                    + (sum_bit_col446.clone() * M31_32.clone()))
                    + (sum_bit_col447.clone() * M31_64.clone()))
                    + (sum_bit_col448.clone() * M31_128.clone()))
                    + (sum_bit_col449.clone() * M31_256.clone()))
                    + (sum_bit_col450.clone() * M31_512.clone()))
                    + (sum_bit_col451.clone() * M31_1024.clone()))
                    + (sum_bit_col452.clone() * M31_2048.clone()))
                    + (sum_bit_col453.clone() * M31_4096.clone()))
                    + (sum_bit_col454.clone() * M31_8192.clone()))
                    + (sum_bit_col455.clone() * M31_16384.clone()))
                    + (sum_bit_col456.clone() * M31_32768.clone()))),
        );
        // state_out low limb.
        eval.add_constraint(
            (input_state_out_2_limb_0_col28.clone()
                - (((((((((((((((sum_bit_col346.clone()
                    + (sum_bit_col347.clone() * M31_2.clone()))
                    + (sum_bit_col348.clone() * M31_4.clone()))
                    + (sum_bit_col349.clone() * M31_8.clone()))
                    + (sum_bit_col350.clone() * M31_16.clone()))
                    + (sum_bit_col351.clone() * M31_32.clone()))
                    + (sum_bit_col352.clone() * M31_64.clone()))
                    + (sum_bit_col353.clone() * M31_128.clone()))
                    + (sum_bit_col354.clone() * M31_256.clone()))
                    + (sum_bit_col355.clone() * M31_512.clone()))
                    + (sum_bit_col356.clone() * M31_1024.clone()))
                    + (sum_bit_col357.clone() * M31_2048.clone()))
                    + (sum_bit_col358.clone() * M31_4096.clone()))
                    + (sum_bit_col359.clone() * M31_8192.clone()))
                    + (sum_bit_col360.clone() * M31_16384.clone()))
                    + (sum_bit_col361.clone() * M31_32768.clone()))),
        );
        // state_out high limb.
        eval.add_constraint(
            (input_state_out_2_limb_1_col29.clone()
                - (((((((((((((((sum_bit_col365.clone()
                    + (sum_bit_col366.clone() * M31_2.clone()))
                    + (sum_bit_col367.clone() * M31_4.clone()))
                    + (sum_bit_col368.clone() * M31_8.clone()))
                    + (sum_bit_col369.clone() * M31_16.clone()))
                    + (sum_bit_col370.clone() * M31_32.clone()))
                    + (sum_bit_col371.clone() * M31_64.clone()))
                    + (sum_bit_col372.clone() * M31_128.clone()))
                    + (sum_bit_col373.clone() * M31_256.clone()))
                    + (sum_bit_col374.clone() * M31_512.clone()))
                    + (sum_bit_col375.clone() * M31_1024.clone()))
                    + (sum_bit_col376.clone() * M31_2048.clone()))
                    + (sum_bit_col377.clone() * M31_4096.clone()))
                    + (sum_bit_col378.clone() * M31_8192.clone()))
                    + (sum_bit_col379.clone() * M31_16384.clone()))
                    + (sum_bit_col380.clone() * M31_32768.clone()))),
        );
        // state_out low limb.
        eval.add_constraint(
            (input_state_out_3_limb_0_col30.clone()
                - (((((((((((((((sum_bit_col270.clone()
                    + (sum_bit_col271.clone() * M31_2.clone()))
                    + (sum_bit_col272.clone() * M31_4.clone()))
                    + (sum_bit_col273.clone() * M31_8.clone()))
                    + (sum_bit_col274.clone() * M31_16.clone()))
                    + (sum_bit_col275.clone() * M31_32.clone()))
                    + (sum_bit_col276.clone() * M31_64.clone()))
                    + (sum_bit_col277.clone() * M31_128.clone()))
                    + (sum_bit_col278.clone() * M31_256.clone()))
                    + (sum_bit_col279.clone() * M31_512.clone()))
                    + (sum_bit_col280.clone() * M31_1024.clone()))
                    + (sum_bit_col281.clone() * M31_2048.clone()))
                    + (sum_bit_col282.clone() * M31_4096.clone()))
                    + (sum_bit_col283.clone() * M31_8192.clone()))
                    + (sum_bit_col284.clone() * M31_16384.clone()))
                    + (sum_bit_col285.clone() * M31_32768.clone()))),
        );
        // state_out high limb.
        eval.add_constraint(
            (input_state_out_3_limb_1_col31.clone()
                - (((((((((((((((sum_bit_col289.clone()
                    + (sum_bit_col290.clone() * M31_2.clone()))
                    + (sum_bit_col291.clone() * M31_4.clone()))
                    + (sum_bit_col292.clone() * M31_8.clone()))
                    + (sum_bit_col293.clone() * M31_16.clone()))
                    + (sum_bit_col294.clone() * M31_32.clone()))
                    + (sum_bit_col295.clone() * M31_64.clone()))
                    + (sum_bit_col296.clone() * M31_128.clone()))
                    + (sum_bit_col297.clone() * M31_256.clone()))
                    + (sum_bit_col298.clone() * M31_512.clone()))
                    + (sum_bit_col299.clone() * M31_1024.clone()))
                    + (sum_bit_col300.clone() * M31_2048.clone()))
                    + (sum_bit_col301.clone() * M31_4096.clone()))
                    + (sum_bit_col302.clone() * M31_8192.clone()))
                    + (sum_bit_col303.clone() * M31_16384.clone()))
                    + (sum_bit_col304.clone() * M31_32768.clone()))),
        );
        // state_out low limb.
        eval.add_constraint(
            (input_state_out_4_limb_0_col32.clone()
                - (((((((((((((((sum_bit_col460.clone()
                    + (sum_bit_col461.clone() * M31_2.clone()))
                    + (sum_bit_col462.clone() * M31_4.clone()))
                    + (sum_bit_col463.clone() * M31_8.clone()))
                    + (sum_bit_col464.clone() * M31_16.clone()))
                    + (sum_bit_col465.clone() * M31_32.clone()))
                    + (sum_bit_col466.clone() * M31_64.clone()))
                    + (sum_bit_col467.clone() * M31_128.clone()))
                    + (sum_bit_col468.clone() * M31_256.clone()))
                    + (sum_bit_col469.clone() * M31_512.clone()))
                    + (sum_bit_col470.clone() * M31_1024.clone()))
                    + (sum_bit_col471.clone() * M31_2048.clone()))
                    + (sum_bit_col472.clone() * M31_4096.clone()))
                    + (sum_bit_col473.clone() * M31_8192.clone()))
                    + (sum_bit_col474.clone() * M31_16384.clone()))
                    + (sum_bit_col475.clone() * M31_32768.clone()))),
        );
        // state_out high limb.
        eval.add_constraint(
            (input_state_out_4_limb_1_col33.clone()
                - (((((((((((((((sum_bit_col479.clone()
                    + (sum_bit_col480.clone() * M31_2.clone()))
                    + (sum_bit_col481.clone() * M31_4.clone()))
                    + (sum_bit_col482.clone() * M31_8.clone()))
                    + (sum_bit_col483.clone() * M31_16.clone()))
                    + (sum_bit_col484.clone() * M31_32.clone()))
                    + (sum_bit_col485.clone() * M31_64.clone()))
                    + (sum_bit_col486.clone() * M31_128.clone()))
                    + (sum_bit_col487.clone() * M31_256.clone()))
                    + (sum_bit_col488.clone() * M31_512.clone()))
                    + (sum_bit_col489.clone() * M31_1024.clone()))
                    + (sum_bit_col490.clone() * M31_2048.clone()))
                    + (sum_bit_col491.clone() * M31_4096.clone()))
                    + (sum_bit_col492.clone() * M31_8192.clone()))
                    + (sum_bit_col493.clone() * M31_16384.clone()))
                    + (sum_bit_col494.clone() * M31_32768.clone()))),
        );
        // state_out low limb.
        eval.add_constraint(
            (input_state_out_5_limb_0_col34.clone()
                - (((((((((((((((sum_bit_col384.clone()
                    + (sum_bit_col385.clone() * M31_2.clone()))
                    + (sum_bit_col386.clone() * M31_4.clone()))
                    + (sum_bit_col387.clone() * M31_8.clone()))
                    + (sum_bit_col388.clone() * M31_16.clone()))
                    + (sum_bit_col389.clone() * M31_32.clone()))
                    + (sum_bit_col390.clone() * M31_64.clone()))
                    + (sum_bit_col391.clone() * M31_128.clone()))
                    + (sum_bit_col392.clone() * M31_256.clone()))
                    + (sum_bit_col393.clone() * M31_512.clone()))
                    + (sum_bit_col394.clone() * M31_1024.clone()))
                    + (sum_bit_col395.clone() * M31_2048.clone()))
                    + (sum_bit_col396.clone() * M31_4096.clone()))
                    + (sum_bit_col397.clone() * M31_8192.clone()))
                    + (sum_bit_col398.clone() * M31_16384.clone()))
                    + (sum_bit_col399.clone() * M31_32768.clone()))),
        );
        // state_out high limb.
        eval.add_constraint(
            (input_state_out_5_limb_1_col35.clone()
                - (((((((((((((((sum_bit_col403.clone()
                    + (sum_bit_col404.clone() * M31_2.clone()))
                    + (sum_bit_col405.clone() * M31_4.clone()))
                    + (sum_bit_col406.clone() * M31_8.clone()))
                    + (sum_bit_col407.clone() * M31_16.clone()))
                    + (sum_bit_col408.clone() * M31_32.clone()))
                    + (sum_bit_col409.clone() * M31_64.clone()))
                    + (sum_bit_col410.clone() * M31_128.clone()))
                    + (sum_bit_col411.clone() * M31_256.clone()))
                    + (sum_bit_col412.clone() * M31_512.clone()))
                    + (sum_bit_col413.clone() * M31_1024.clone()))
                    + (sum_bit_col414.clone() * M31_2048.clone()))
                    + (sum_bit_col415.clone() * M31_4096.clone()))
                    + (sum_bit_col416.clone() * M31_8192.clone()))
                    + (sum_bit_col417.clone() * M31_16384.clone()))
                    + (sum_bit_col418.clone() * M31_32768.clone()))),
        );
        // state_out low limb.
        eval.add_constraint(
            (input_state_out_6_limb_0_col36.clone()
                - (((((((((((((((sum_bit_col308.clone()
                    + (sum_bit_col309.clone() * M31_2.clone()))
                    + (sum_bit_col310.clone() * M31_4.clone()))
                    + (sum_bit_col311.clone() * M31_8.clone()))
                    + (sum_bit_col312.clone() * M31_16.clone()))
                    + (sum_bit_col313.clone() * M31_32.clone()))
                    + (sum_bit_col314.clone() * M31_64.clone()))
                    + (sum_bit_col315.clone() * M31_128.clone()))
                    + (sum_bit_col316.clone() * M31_256.clone()))
                    + (sum_bit_col317.clone() * M31_512.clone()))
                    + (sum_bit_col318.clone() * M31_1024.clone()))
                    + (sum_bit_col319.clone() * M31_2048.clone()))
                    + (sum_bit_col320.clone() * M31_4096.clone()))
                    + (sum_bit_col321.clone() * M31_8192.clone()))
                    + (sum_bit_col322.clone() * M31_16384.clone()))
                    + (sum_bit_col323.clone() * M31_32768.clone()))),
        );
        // state_out high limb.
        eval.add_constraint(
            (input_state_out_6_limb_1_col37.clone()
                - (((((((((((((((sum_bit_col327.clone()
                    + (sum_bit_col328.clone() * M31_2.clone()))
                    + (sum_bit_col329.clone() * M31_4.clone()))
                    + (sum_bit_col330.clone() * M31_8.clone()))
                    + (sum_bit_col331.clone() * M31_16.clone()))
                    + (sum_bit_col332.clone() * M31_32.clone()))
                    + (sum_bit_col333.clone() * M31_64.clone()))
                    + (sum_bit_col334.clone() * M31_128.clone()))
                    + (sum_bit_col335.clone() * M31_256.clone()))
                    + (sum_bit_col336.clone() * M31_512.clone()))
                    + (sum_bit_col337.clone() * M31_1024.clone()))
                    + (sum_bit_col338.clone() * M31_2048.clone()))
                    + (sum_bit_col339.clone() * M31_4096.clone()))
                    + (sum_bit_col340.clone() * M31_8192.clone()))
                    + (sum_bit_col341.clone() * M31_16384.clone()))
                    + (sum_bit_col342.clone() * M31_32768.clone()))),
        );
        // state_out low limb.
        eval.add_constraint(
            (input_state_out_7_limb_0_col38.clone()
                - (((((((((((((((sum_bit_col232.clone()
                    + (sum_bit_col233.clone() * M31_2.clone()))
                    + (sum_bit_col234.clone() * M31_4.clone()))
                    + (sum_bit_col235.clone() * M31_8.clone()))
                    + (sum_bit_col236.clone() * M31_16.clone()))
                    + (sum_bit_col237.clone() * M31_32.clone()))
                    + (sum_bit_col238.clone() * M31_64.clone()))
                    + (sum_bit_col239.clone() * M31_128.clone()))
                    + (sum_bit_col240.clone() * M31_256.clone()))
                    + (sum_bit_col241.clone() * M31_512.clone()))
                    + (sum_bit_col242.clone() * M31_1024.clone()))
                    + (sum_bit_col243.clone() * M31_2048.clone()))
                    + (sum_bit_col244.clone() * M31_4096.clone()))
                    + (sum_bit_col245.clone() * M31_8192.clone()))
                    + (sum_bit_col246.clone() * M31_16384.clone()))
                    + (sum_bit_col247.clone() * M31_32768.clone()))),
        );
        // state_out high limb.
        eval.add_constraint(
            (input_state_out_7_limb_1_col39.clone()
                - (((((((((((((((sum_bit_col251.clone()
                    + (sum_bit_col252.clone() * M31_2.clone()))
                    + (sum_bit_col253.clone() * M31_4.clone()))
                    + (sum_bit_col254.clone() * M31_8.clone()))
                    + (sum_bit_col255.clone() * M31_16.clone()))
                    + (sum_bit_col256.clone() * M31_32.clone()))
                    + (sum_bit_col257.clone() * M31_64.clone()))
                    + (sum_bit_col258.clone() * M31_128.clone()))
                    + (sum_bit_col259.clone() * M31_256.clone()))
                    + (sum_bit_col260.clone() * M31_512.clone()))
                    + (sum_bit_col261.clone() * M31_1024.clone()))
                    + (sum_bit_col262.clone() * M31_2048.clone()))
                    + (sum_bit_col263.clone() * M31_4096.clone()))
                    + (sum_bit_col264.clone() * M31_8192.clone()))
                    + (sum_bit_col265.clone() * M31_16384.clone()))
                    + (sum_bit_col266.clone() * M31_32768.clone()))),
        );
        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_state_in_3_limb_0_col6.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_state_in_3_limb_1_col7.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_state_in_7_limb_0_col14.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_state_in_7_limb_1_col15.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_w_0_limb_0_col16.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_w_0_limb_1_col17.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_w_1_limb_0_col18.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_w_1_limb_1_col19.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_w_2_limb_0_col20.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_w_2_limb_1_col21.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_w_3_limb_0_col22.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_w_3_limb_1_col23.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_in_addr_0.clone(),
                input_state_in_0_limb_0_col0.clone(),
                input_state_in_0_limb_1_col1.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_in_addr_1.clone(),
                input_state_in_1_limb_0_col2.clone(),
                input_state_in_1_limb_1_col3.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_in_addr_2.clone(),
                input_state_in_2_limb_0_col4.clone(),
                input_state_in_2_limb_1_col5.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_in_addr_3.clone(),
                input_state_in_3_limb_0_col6.clone(),
                input_state_in_3_limb_1_col7.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_in_addr_4.clone(),
                input_state_in_4_limb_0_col8.clone(),
                input_state_in_4_limb_1_col9.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_in_addr_5.clone(),
                input_state_in_5_limb_0_col10.clone(),
                input_state_in_5_limb_1_col11.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_in_addr_6.clone(),
                input_state_in_6_limb_0_col12.clone(),
                input_state_in_6_limb_1_col13.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_in_addr_7.clone(),
                input_state_in_7_limb_0_col14.clone(),
                input_state_in_7_limb_1_col15.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_w_addr_0.clone(),
                input_w_0_limb_0_col16.clone(),
                input_w_0_limb_1_col17.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_w_addr_1.clone(),
                input_w_1_limb_0_col18.clone(),
                input_w_1_limb_1_col19.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_w_addr_2.clone(),
                input_w_2_limb_0_col20.clone(),
                input_w_2_limb_1_col21.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_w_addr_3.clone(),
                input_w_3_limb_0_col22.clone(),
                input_w_3_limb_1_col23.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(sha256_rounds_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_out_addr_0.clone(),
                input_state_out_0_limb_0_col24.clone(),
                input_state_out_0_limb_1_col25.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(sha256_rounds_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_out_addr_1.clone(),
                input_state_out_1_limb_0_col26.clone(),
                input_state_out_1_limb_1_col27.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(sha256_rounds_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_out_addr_2.clone(),
                input_state_out_2_limb_0_col28.clone(),
                input_state_out_2_limb_1_col29.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(sha256_rounds_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_out_addr_3.clone(),
                input_state_out_3_limb_0_col30.clone(),
                input_state_out_3_limb_1_col31.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(sha256_rounds_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_out_addr_4.clone(),
                input_state_out_4_limb_0_col32.clone(),
                input_state_out_4_limb_1_col33.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(sha256_rounds_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_out_addr_5.clone(),
                input_state_out_5_limb_0_col34.clone(),
                input_state_out_5_limb_1_col35.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(sha256_rounds_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_out_addr_6.clone(),
                input_state_out_6_limb_0_col36.clone(),
                input_state_out_6_limb_1_col37.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(sha256_rounds_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                sha256_rounds_state_out_addr_7.clone(),
                input_state_out_7_limb_0_col38.clone(),
                input_state_out_7_limb_1_col39.clone(),
            ],
        ));

        eval.finalize_logup_in_pairs();
        eval
    }
}

#[cfg(test)]
mod tests {
    use num_traits::Zero;
    use rand::rngs::SmallRng;
    use rand::{Rng, SeedableRng};
    use stwo::core::fields::qm31::QM31;
    use stwo_constraint_framework::expr::ExprEvaluator;

    use super::*;

    #[test]
    fn sha_256_rounds_constraints_regression() {
        let mut rng = SmallRng::seed_from_u64(0);
        let eval = Eval {
            claim: Claim { log_size: 4 },
            common_lookup_elements: relations::CommonLookupElements::dummy(),
        };
        let expr_eval = eval.evaluate(ExprEvaluator::new());
        let assignment = expr_eval.random_assignment();

        let mut sum = QM31::zero();
        for c in expr_eval.constraints {
            sum += c.assign(&assignment) * rng.random::<QM31>();
        }

        constraints_regression_test_values::SHA_256_ROUNDS.assert_debug_eq(&sum);
    }
}
