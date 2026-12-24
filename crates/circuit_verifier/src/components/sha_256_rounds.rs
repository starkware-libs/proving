// This file was created by the AIR team.

use super::prelude::*;

pub const N_TRACE_COLUMNS: usize = 536;
pub const N_INTERACTION_COLUMNS: usize = 64;

pub const RELATION_USES_PER_ROW: [RelationUse; 2] = [
    RelationUse { relation_id: "Gate", uses: 12 },
    RelationUse { relation_id: "RangeCheck_16", uses: 12 },
];

#[allow(unused_variables)]
#[allow(clippy::large_unopt_stack_frames)]
pub fn accumulate_constraints<Value: IValue>(
    input: &[Var],
    context: &mut Context<Value>,
    component_data: &dyn ComponentDataTrait<Value>,
    acc: &mut CompositionConstraintAccumulator,
) {
    let [
        input_state_in_0_limb_0_col0,
        input_state_in_0_limb_1_col1,
        input_state_in_1_limb_0_col2,
        input_state_in_1_limb_1_col3,
        input_state_in_2_limb_0_col4,
        input_state_in_2_limb_1_col5,
        input_state_in_3_limb_0_col6,
        input_state_in_3_limb_1_col7,
        input_state_in_4_limb_0_col8,
        input_state_in_4_limb_1_col9,
        input_state_in_5_limb_0_col10,
        input_state_in_5_limb_1_col11,
        input_state_in_6_limb_0_col12,
        input_state_in_6_limb_1_col13,
        input_state_in_7_limb_0_col14,
        input_state_in_7_limb_1_col15,
        input_w_0_limb_0_col16,
        input_w_0_limb_1_col17,
        input_w_1_limb_0_col18,
        input_w_1_limb_1_col19,
        input_w_2_limb_0_col20,
        input_w_2_limb_1_col21,
        input_w_3_limb_0_col22,
        input_w_3_limb_1_col23,
        input_state_out_0_limb_0_col24,
        input_state_out_0_limb_1_col25,
        input_state_out_1_limb_0_col26,
        input_state_out_1_limb_1_col27,
        input_state_out_2_limb_0_col28,
        input_state_out_2_limb_1_col29,
        input_state_out_3_limb_0_col30,
        input_state_out_3_limb_1_col31,
        input_state_out_4_limb_0_col32,
        input_state_out_4_limb_1_col33,
        input_state_out_5_limb_0_col34,
        input_state_out_5_limb_1_col35,
        input_state_out_6_limb_0_col36,
        input_state_out_6_limb_1_col37,
        input_state_out_7_limb_0_col38,
        input_state_out_7_limb_1_col39,
        sha256_bit_col40,
        sha256_bit_col41,
        sha256_bit_col42,
        sha256_bit_col43,
        sha256_bit_col44,
        sha256_bit_col45,
        sha256_bit_col46,
        sha256_bit_col47,
        sha256_bit_col48,
        sha256_bit_col49,
        sha256_bit_col50,
        sha256_bit_col51,
        sha256_bit_col52,
        sha256_bit_col53,
        sha256_bit_col54,
        sha256_bit_col55,
        sha256_bit_col56,
        sha256_bit_col57,
        sha256_bit_col58,
        sha256_bit_col59,
        sha256_bit_col60,
        sha256_bit_col61,
        sha256_bit_col62,
        sha256_bit_col63,
        sha256_bit_col64,
        sha256_bit_col65,
        sha256_bit_col66,
        sha256_bit_col67,
        sha256_bit_col68,
        sha256_bit_col69,
        sha256_bit_col70,
        sha256_bit_col71,
        sha256_bit_col72,
        sha256_bit_col73,
        sha256_bit_col74,
        sha256_bit_col75,
        sha256_bit_col76,
        sha256_bit_col77,
        sha256_bit_col78,
        sha256_bit_col79,
        sha256_bit_col80,
        sha256_bit_col81,
        sha256_bit_col82,
        sha256_bit_col83,
        sha256_bit_col84,
        sha256_bit_col85,
        sha256_bit_col86,
        sha256_bit_col87,
        sha256_bit_col88,
        sha256_bit_col89,
        sha256_bit_col90,
        sha256_bit_col91,
        sha256_bit_col92,
        sha256_bit_col93,
        sha256_bit_col94,
        sha256_bit_col95,
        sha256_bit_col96,
        sha256_bit_col97,
        sha256_bit_col98,
        sha256_bit_col99,
        sha256_bit_col100,
        sha256_bit_col101,
        sha256_bit_col102,
        sha256_bit_col103,
        sha256_bit_col104,
        sha256_bit_col105,
        sha256_bit_col106,
        sha256_bit_col107,
        sha256_bit_col108,
        sha256_bit_col109,
        sha256_bit_col110,
        sha256_bit_col111,
        sha256_bit_col112,
        sha256_bit_col113,
        sha256_bit_col114,
        sha256_bit_col115,
        sha256_bit_col116,
        sha256_bit_col117,
        sha256_bit_col118,
        sha256_bit_col119,
        sha256_bit_col120,
        sha256_bit_col121,
        sha256_bit_col122,
        sha256_bit_col123,
        sha256_bit_col124,
        sha256_bit_col125,
        sha256_bit_col126,
        sha256_bit_col127,
        sha256_bit_col128,
        sha256_bit_col129,
        sha256_bit_col130,
        sha256_bit_col131,
        sha256_bit_col132,
        sha256_bit_col133,
        sha256_bit_col134,
        sha256_bit_col135,
        sha256_bit_col136,
        sha256_bit_col137,
        sha256_bit_col138,
        sha256_bit_col139,
        sha256_bit_col140,
        sha256_bit_col141,
        sha256_bit_col142,
        sha256_bit_col143,
        sha256_bit_col144,
        sha256_bit_col145,
        sha256_bit_col146,
        sha256_bit_col147,
        sha256_bit_col148,
        sha256_bit_col149,
        sha256_bit_col150,
        sha256_bit_col151,
        sha256_bit_col152,
        sha256_bit_col153,
        sha256_bit_col154,
        sha256_bit_col155,
        sha256_bit_col156,
        sha256_bit_col157,
        sha256_bit_col158,
        sha256_bit_col159,
        sha256_bit_col160,
        sha256_bit_col161,
        sha256_bit_col162,
        sha256_bit_col163,
        sha256_bit_col164,
        sha256_bit_col165,
        sha256_bit_col166,
        sha256_bit_col167,
        sha256_bit_col168,
        sha256_bit_col169,
        sha256_bit_col170,
        sha256_bit_col171,
        sha256_bit_col172,
        sha256_bit_col173,
        sha256_bit_col174,
        sha256_bit_col175,
        sha256_bit_col176,
        sha256_bit_col177,
        sha256_bit_col178,
        sha256_bit_col179,
        sha256_bit_col180,
        sha256_bit_col181,
        sha256_bit_col182,
        sha256_bit_col183,
        sha256_bit_col184,
        sha256_bit_col185,
        sha256_bit_col186,
        sha256_bit_col187,
        sha256_bit_col188,
        sha256_bit_col189,
        sha256_bit_col190,
        sha256_bit_col191,
        sha256_bit_col192,
        sha256_bit_col193,
        sha256_bit_col194,
        sha256_bit_col195,
        sha256_bit_col196,
        sha256_bit_col197,
        sha256_bit_col198,
        sha256_bit_col199,
        sha256_bit_col200,
        sha256_bit_col201,
        sha256_bit_col202,
        sha256_bit_col203,
        sha256_bit_col204,
        sha256_bit_col205,
        sha256_bit_col206,
        sha256_bit_col207,
        sha256_bit_col208,
        sha256_bit_col209,
        sha256_bit_col210,
        sha256_bit_col211,
        sha256_bit_col212,
        sha256_bit_col213,
        sha256_bit_col214,
        sha256_bit_col215,
        sha256_bit_col216,
        sha256_bit_col217,
        sha256_bit_col218,
        sha256_bit_col219,
        sha256_bit_col220,
        sha256_bit_col221,
        sha256_bit_col222,
        sha256_bit_col223,
        sha256_bit_col224,
        sha256_bit_col225,
        sha256_bit_col226,
        sha256_bit_col227,
        sha256_bit_col228,
        sha256_bit_col229,
        sha256_bit_col230,
        sha256_bit_col231,
        sum_bit_col232,
        sum_bit_col233,
        sum_bit_col234,
        sum_bit_col235,
        sum_bit_col236,
        sum_bit_col237,
        sum_bit_col238,
        sum_bit_col239,
        sum_bit_col240,
        sum_bit_col241,
        sum_bit_col242,
        sum_bit_col243,
        sum_bit_col244,
        sum_bit_col245,
        sum_bit_col246,
        sum_bit_col247,
        carry_lo_bit_col248,
        carry_lo_bit_col249,
        carry_lo_bit_col250,
        sum_bit_col251,
        sum_bit_col252,
        sum_bit_col253,
        sum_bit_col254,
        sum_bit_col255,
        sum_bit_col256,
        sum_bit_col257,
        sum_bit_col258,
        sum_bit_col259,
        sum_bit_col260,
        sum_bit_col261,
        sum_bit_col262,
        sum_bit_col263,
        sum_bit_col264,
        sum_bit_col265,
        sum_bit_col266,
        carry_hi_bit_col267,
        carry_hi_bit_col268,
        carry_hi_bit_col269,
        sum_bit_col270,
        sum_bit_col271,
        sum_bit_col272,
        sum_bit_col273,
        sum_bit_col274,
        sum_bit_col275,
        sum_bit_col276,
        sum_bit_col277,
        sum_bit_col278,
        sum_bit_col279,
        sum_bit_col280,
        sum_bit_col281,
        sum_bit_col282,
        sum_bit_col283,
        sum_bit_col284,
        sum_bit_col285,
        carry_lo_bit_col286,
        carry_lo_bit_col287,
        carry_lo_bit_col288,
        sum_bit_col289,
        sum_bit_col290,
        sum_bit_col291,
        sum_bit_col292,
        sum_bit_col293,
        sum_bit_col294,
        sum_bit_col295,
        sum_bit_col296,
        sum_bit_col297,
        sum_bit_col298,
        sum_bit_col299,
        sum_bit_col300,
        sum_bit_col301,
        sum_bit_col302,
        sum_bit_col303,
        sum_bit_col304,
        carry_hi_bit_col305,
        carry_hi_bit_col306,
        carry_hi_bit_col307,
        sum_bit_col308,
        sum_bit_col309,
        sum_bit_col310,
        sum_bit_col311,
        sum_bit_col312,
        sum_bit_col313,
        sum_bit_col314,
        sum_bit_col315,
        sum_bit_col316,
        sum_bit_col317,
        sum_bit_col318,
        sum_bit_col319,
        sum_bit_col320,
        sum_bit_col321,
        sum_bit_col322,
        sum_bit_col323,
        carry_lo_bit_col324,
        carry_lo_bit_col325,
        carry_lo_bit_col326,
        sum_bit_col327,
        sum_bit_col328,
        sum_bit_col329,
        sum_bit_col330,
        sum_bit_col331,
        sum_bit_col332,
        sum_bit_col333,
        sum_bit_col334,
        sum_bit_col335,
        sum_bit_col336,
        sum_bit_col337,
        sum_bit_col338,
        sum_bit_col339,
        sum_bit_col340,
        sum_bit_col341,
        sum_bit_col342,
        carry_hi_bit_col343,
        carry_hi_bit_col344,
        carry_hi_bit_col345,
        sum_bit_col346,
        sum_bit_col347,
        sum_bit_col348,
        sum_bit_col349,
        sum_bit_col350,
        sum_bit_col351,
        sum_bit_col352,
        sum_bit_col353,
        sum_bit_col354,
        sum_bit_col355,
        sum_bit_col356,
        sum_bit_col357,
        sum_bit_col358,
        sum_bit_col359,
        sum_bit_col360,
        sum_bit_col361,
        carry_lo_bit_col362,
        carry_lo_bit_col363,
        carry_lo_bit_col364,
        sum_bit_col365,
        sum_bit_col366,
        sum_bit_col367,
        sum_bit_col368,
        sum_bit_col369,
        sum_bit_col370,
        sum_bit_col371,
        sum_bit_col372,
        sum_bit_col373,
        sum_bit_col374,
        sum_bit_col375,
        sum_bit_col376,
        sum_bit_col377,
        sum_bit_col378,
        sum_bit_col379,
        sum_bit_col380,
        carry_hi_bit_col381,
        carry_hi_bit_col382,
        carry_hi_bit_col383,
        sum_bit_col384,
        sum_bit_col385,
        sum_bit_col386,
        sum_bit_col387,
        sum_bit_col388,
        sum_bit_col389,
        sum_bit_col390,
        sum_bit_col391,
        sum_bit_col392,
        sum_bit_col393,
        sum_bit_col394,
        sum_bit_col395,
        sum_bit_col396,
        sum_bit_col397,
        sum_bit_col398,
        sum_bit_col399,
        carry_lo_bit_col400,
        carry_lo_bit_col401,
        carry_lo_bit_col402,
        sum_bit_col403,
        sum_bit_col404,
        sum_bit_col405,
        sum_bit_col406,
        sum_bit_col407,
        sum_bit_col408,
        sum_bit_col409,
        sum_bit_col410,
        sum_bit_col411,
        sum_bit_col412,
        sum_bit_col413,
        sum_bit_col414,
        sum_bit_col415,
        sum_bit_col416,
        sum_bit_col417,
        sum_bit_col418,
        carry_hi_bit_col419,
        carry_hi_bit_col420,
        carry_hi_bit_col421,
        sum_bit_col422,
        sum_bit_col423,
        sum_bit_col424,
        sum_bit_col425,
        sum_bit_col426,
        sum_bit_col427,
        sum_bit_col428,
        sum_bit_col429,
        sum_bit_col430,
        sum_bit_col431,
        sum_bit_col432,
        sum_bit_col433,
        sum_bit_col434,
        sum_bit_col435,
        sum_bit_col436,
        sum_bit_col437,
        carry_lo_bit_col438,
        carry_lo_bit_col439,
        carry_lo_bit_col440,
        sum_bit_col441,
        sum_bit_col442,
        sum_bit_col443,
        sum_bit_col444,
        sum_bit_col445,
        sum_bit_col446,
        sum_bit_col447,
        sum_bit_col448,
        sum_bit_col449,
        sum_bit_col450,
        sum_bit_col451,
        sum_bit_col452,
        sum_bit_col453,
        sum_bit_col454,
        sum_bit_col455,
        sum_bit_col456,
        carry_hi_bit_col457,
        carry_hi_bit_col458,
        carry_hi_bit_col459,
        sum_bit_col460,
        sum_bit_col461,
        sum_bit_col462,
        sum_bit_col463,
        sum_bit_col464,
        sum_bit_col465,
        sum_bit_col466,
        sum_bit_col467,
        sum_bit_col468,
        sum_bit_col469,
        sum_bit_col470,
        sum_bit_col471,
        sum_bit_col472,
        sum_bit_col473,
        sum_bit_col474,
        sum_bit_col475,
        carry_lo_bit_col476,
        carry_lo_bit_col477,
        carry_lo_bit_col478,
        sum_bit_col479,
        sum_bit_col480,
        sum_bit_col481,
        sum_bit_col482,
        sum_bit_col483,
        sum_bit_col484,
        sum_bit_col485,
        sum_bit_col486,
        sum_bit_col487,
        sum_bit_col488,
        sum_bit_col489,
        sum_bit_col490,
        sum_bit_col491,
        sum_bit_col492,
        sum_bit_col493,
        sum_bit_col494,
        carry_hi_bit_col495,
        carry_hi_bit_col496,
        carry_hi_bit_col497,
        sum_bit_col498,
        sum_bit_col499,
        sum_bit_col500,
        sum_bit_col501,
        sum_bit_col502,
        sum_bit_col503,
        sum_bit_col504,
        sum_bit_col505,
        sum_bit_col506,
        sum_bit_col507,
        sum_bit_col508,
        sum_bit_col509,
        sum_bit_col510,
        sum_bit_col511,
        sum_bit_col512,
        sum_bit_col513,
        carry_lo_bit_col514,
        carry_lo_bit_col515,
        carry_lo_bit_col516,
        sum_bit_col517,
        sum_bit_col518,
        sum_bit_col519,
        sum_bit_col520,
        sum_bit_col521,
        sum_bit_col522,
        sum_bit_col523,
        sum_bit_col524,
        sum_bit_col525,
        sum_bit_col526,
        sum_bit_col527,
        sum_bit_col528,
        sum_bit_col529,
        sum_bit_col530,
        sum_bit_col531,
        sum_bit_col532,
        carry_hi_bit_col533,
        carry_hi_bit_col534,
        carry_hi_bit_col535,
    ] = input.try_into().unwrap();
    let sha256_rounds_k_hi_0 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_k_hi_0".to_owned() });
    let sha256_rounds_k_hi_1 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_k_hi_1".to_owned() });
    let sha256_rounds_k_hi_2 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_k_hi_2".to_owned() });
    let sha256_rounds_k_hi_3 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_k_hi_3".to_owned() });
    let sha256_rounds_k_lo_0 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_k_lo_0".to_owned() });
    let sha256_rounds_k_lo_1 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_k_lo_1".to_owned() });
    let sha256_rounds_k_lo_2 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_k_lo_2".to_owned() });
    let sha256_rounds_k_lo_3 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_k_lo_3".to_owned() });
    let sha256_rounds_multiplicity = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_multiplicity".to_owned(),
    });
    let sha256_rounds_state_in_addr_0 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_in_addr_0".to_owned(),
    });
    let sha256_rounds_state_in_addr_1 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_in_addr_1".to_owned(),
    });
    let sha256_rounds_state_in_addr_2 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_in_addr_2".to_owned(),
    });
    let sha256_rounds_state_in_addr_3 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_in_addr_3".to_owned(),
    });
    let sha256_rounds_state_in_addr_4 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_in_addr_4".to_owned(),
    });
    let sha256_rounds_state_in_addr_5 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_in_addr_5".to_owned(),
    });
    let sha256_rounds_state_in_addr_6 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_in_addr_6".to_owned(),
    });
    let sha256_rounds_state_in_addr_7 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_in_addr_7".to_owned(),
    });
    let sha256_rounds_state_out_addr_0 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_out_addr_0".to_owned(),
    });
    let sha256_rounds_state_out_addr_1 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_out_addr_1".to_owned(),
    });
    let sha256_rounds_state_out_addr_2 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_out_addr_2".to_owned(),
    });
    let sha256_rounds_state_out_addr_3 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_out_addr_3".to_owned(),
    });
    let sha256_rounds_state_out_addr_4 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_out_addr_4".to_owned(),
    });
    let sha256_rounds_state_out_addr_5 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_out_addr_5".to_owned(),
    });
    let sha256_rounds_state_out_addr_6 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_out_addr_6".to_owned(),
    });
    let sha256_rounds_state_out_addr_7 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "sha256_rounds_state_out_addr_7".to_owned(),
    });
    let sha256_rounds_w_addr_0 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_w_addr_0".to_owned() });
    let sha256_rounds_w_addr_1 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_w_addr_1".to_owned() });
    let sha256_rounds_w_addr_2 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_w_addr_2".to_owned() });
    let sha256_rounds_w_addr_3 = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "sha256_rounds_w_addr_3".to_owned() });

    // bit is 0 or 1.
    let constraint_0_value = eval!(context, (sha256_bit_col40) * ((sha256_bit_col40) - (1)));
    acc.add_constraint(context, constraint_0_value);

    // bit is 0 or 1.
    let constraint_1_value = eval!(context, (sha256_bit_col41) * ((sha256_bit_col41) - (1)));
    acc.add_constraint(context, constraint_1_value);

    // bit is 0 or 1.
    let constraint_2_value = eval!(context, (sha256_bit_col42) * ((sha256_bit_col42) - (1)));
    acc.add_constraint(context, constraint_2_value);

    // bit is 0 or 1.
    let constraint_3_value = eval!(context, (sha256_bit_col43) * ((sha256_bit_col43) - (1)));
    acc.add_constraint(context, constraint_3_value);

    // bit is 0 or 1.
    let constraint_4_value = eval!(context, (sha256_bit_col44) * ((sha256_bit_col44) - (1)));
    acc.add_constraint(context, constraint_4_value);

    // bit is 0 or 1.
    let constraint_5_value = eval!(context, (sha256_bit_col45) * ((sha256_bit_col45) - (1)));
    acc.add_constraint(context, constraint_5_value);

    // bit is 0 or 1.
    let constraint_6_value = eval!(context, (sha256_bit_col46) * ((sha256_bit_col46) - (1)));
    acc.add_constraint(context, constraint_6_value);

    // bit is 0 or 1.
    let constraint_7_value = eval!(context, (sha256_bit_col47) * ((sha256_bit_col47) - (1)));
    acc.add_constraint(context, constraint_7_value);

    // bit is 0 or 1.
    let constraint_8_value = eval!(context, (sha256_bit_col48) * ((sha256_bit_col48) - (1)));
    acc.add_constraint(context, constraint_8_value);

    // bit is 0 or 1.
    let constraint_9_value = eval!(context, (sha256_bit_col49) * ((sha256_bit_col49) - (1)));
    acc.add_constraint(context, constraint_9_value);

    // bit is 0 or 1.
    let constraint_10_value = eval!(context, (sha256_bit_col50) * ((sha256_bit_col50) - (1)));
    acc.add_constraint(context, constraint_10_value);

    // bit is 0 or 1.
    let constraint_11_value = eval!(context, (sha256_bit_col51) * ((sha256_bit_col51) - (1)));
    acc.add_constraint(context, constraint_11_value);

    // bit is 0 or 1.
    let constraint_12_value = eval!(context, (sha256_bit_col52) * ((sha256_bit_col52) - (1)));
    acc.add_constraint(context, constraint_12_value);

    // bit is 0 or 1.
    let constraint_13_value = eval!(context, (sha256_bit_col53) * ((sha256_bit_col53) - (1)));
    acc.add_constraint(context, constraint_13_value);

    // bit is 0 or 1.
    let constraint_14_value = eval!(context, (sha256_bit_col54) * ((sha256_bit_col54) - (1)));
    acc.add_constraint(context, constraint_14_value);

    // bit is 0 or 1.
    let constraint_15_value = eval!(context, (sha256_bit_col55) * ((sha256_bit_col55) - (1)));
    acc.add_constraint(context, constraint_15_value);

    // bit is 0 or 1.
    let constraint_16_value = eval!(context, (sha256_bit_col56) * ((sha256_bit_col56) - (1)));
    acc.add_constraint(context, constraint_16_value);

    // bit is 0 or 1.
    let constraint_17_value = eval!(context, (sha256_bit_col57) * ((sha256_bit_col57) - (1)));
    acc.add_constraint(context, constraint_17_value);

    // bit is 0 or 1.
    let constraint_18_value = eval!(context, (sha256_bit_col58) * ((sha256_bit_col58) - (1)));
    acc.add_constraint(context, constraint_18_value);

    // bit is 0 or 1.
    let constraint_19_value = eval!(context, (sha256_bit_col59) * ((sha256_bit_col59) - (1)));
    acc.add_constraint(context, constraint_19_value);

    // bit is 0 or 1.
    let constraint_20_value = eval!(context, (sha256_bit_col60) * ((sha256_bit_col60) - (1)));
    acc.add_constraint(context, constraint_20_value);

    // bit is 0 or 1.
    let constraint_21_value = eval!(context, (sha256_bit_col61) * ((sha256_bit_col61) - (1)));
    acc.add_constraint(context, constraint_21_value);

    // bit is 0 or 1.
    let constraint_22_value = eval!(context, (sha256_bit_col62) * ((sha256_bit_col62) - (1)));
    acc.add_constraint(context, constraint_22_value);

    // bit is 0 or 1.
    let constraint_23_value = eval!(context, (sha256_bit_col63) * ((sha256_bit_col63) - (1)));
    acc.add_constraint(context, constraint_23_value);

    // bit is 0 or 1.
    let constraint_24_value = eval!(context, (sha256_bit_col64) * ((sha256_bit_col64) - (1)));
    acc.add_constraint(context, constraint_24_value);

    // bit is 0 or 1.
    let constraint_25_value = eval!(context, (sha256_bit_col65) * ((sha256_bit_col65) - (1)));
    acc.add_constraint(context, constraint_25_value);

    // bit is 0 or 1.
    let constraint_26_value = eval!(context, (sha256_bit_col66) * ((sha256_bit_col66) - (1)));
    acc.add_constraint(context, constraint_26_value);

    // bit is 0 or 1.
    let constraint_27_value = eval!(context, (sha256_bit_col67) * ((sha256_bit_col67) - (1)));
    acc.add_constraint(context, constraint_27_value);

    // bit is 0 or 1.
    let constraint_28_value = eval!(context, (sha256_bit_col68) * ((sha256_bit_col68) - (1)));
    acc.add_constraint(context, constraint_28_value);

    // bit is 0 or 1.
    let constraint_29_value = eval!(context, (sha256_bit_col69) * ((sha256_bit_col69) - (1)));
    acc.add_constraint(context, constraint_29_value);

    // bit is 0 or 1.
    let constraint_30_value = eval!(context, (sha256_bit_col70) * ((sha256_bit_col70) - (1)));
    acc.add_constraint(context, constraint_30_value);

    // bit is 0 or 1.
    let constraint_31_value = eval!(context, (sha256_bit_col71) * ((sha256_bit_col71) - (1)));
    acc.add_constraint(context, constraint_31_value);

    // low limb recomposition.
    let constraint_32_value = eval!(
        context,
        (input_state_in_0_limb_0_col0)
            - ((((((((((((((((sha256_bit_col40) + ((sha256_bit_col41) * (2)))
                + ((sha256_bit_col42) * (4)))
                + ((sha256_bit_col43) * (8)))
                + ((sha256_bit_col44) * (16)))
                + ((sha256_bit_col45) * (32)))
                + ((sha256_bit_col46) * (64)))
                + ((sha256_bit_col47) * (128)))
                + ((sha256_bit_col48) * (256)))
                + ((sha256_bit_col49) * (512)))
                + ((sha256_bit_col50) * (1024)))
                + ((sha256_bit_col51) * (2048)))
                + ((sha256_bit_col52) * (4096)))
                + ((sha256_bit_col53) * (8192)))
                + ((sha256_bit_col54) * (16384)))
                + ((sha256_bit_col55) * (32768)))
    );
    acc.add_constraint(context, constraint_32_value);

    // high limb recomposition.
    let constraint_33_value = eval!(
        context,
        (input_state_in_0_limb_1_col1)
            - ((((((((((((((((sha256_bit_col56) + ((sha256_bit_col57) * (2)))
                + ((sha256_bit_col58) * (4)))
                + ((sha256_bit_col59) * (8)))
                + ((sha256_bit_col60) * (16)))
                + ((sha256_bit_col61) * (32)))
                + ((sha256_bit_col62) * (64)))
                + ((sha256_bit_col63) * (128)))
                + ((sha256_bit_col64) * (256)))
                + ((sha256_bit_col65) * (512)))
                + ((sha256_bit_col66) * (1024)))
                + ((sha256_bit_col67) * (2048)))
                + ((sha256_bit_col68) * (4096)))
                + ((sha256_bit_col69) * (8192)))
                + ((sha256_bit_col70) * (16384)))
                + ((sha256_bit_col71) * (32768)))
    );
    acc.add_constraint(context, constraint_33_value);

    // bit is 0 or 1.
    let constraint_34_value = eval!(context, (sha256_bit_col72) * ((sha256_bit_col72) - (1)));
    acc.add_constraint(context, constraint_34_value);

    // bit is 0 or 1.
    let constraint_35_value = eval!(context, (sha256_bit_col73) * ((sha256_bit_col73) - (1)));
    acc.add_constraint(context, constraint_35_value);

    // bit is 0 or 1.
    let constraint_36_value = eval!(context, (sha256_bit_col74) * ((sha256_bit_col74) - (1)));
    acc.add_constraint(context, constraint_36_value);

    // bit is 0 or 1.
    let constraint_37_value = eval!(context, (sha256_bit_col75) * ((sha256_bit_col75) - (1)));
    acc.add_constraint(context, constraint_37_value);

    // bit is 0 or 1.
    let constraint_38_value = eval!(context, (sha256_bit_col76) * ((sha256_bit_col76) - (1)));
    acc.add_constraint(context, constraint_38_value);

    // bit is 0 or 1.
    let constraint_39_value = eval!(context, (sha256_bit_col77) * ((sha256_bit_col77) - (1)));
    acc.add_constraint(context, constraint_39_value);

    // bit is 0 or 1.
    let constraint_40_value = eval!(context, (sha256_bit_col78) * ((sha256_bit_col78) - (1)));
    acc.add_constraint(context, constraint_40_value);

    // bit is 0 or 1.
    let constraint_41_value = eval!(context, (sha256_bit_col79) * ((sha256_bit_col79) - (1)));
    acc.add_constraint(context, constraint_41_value);

    // bit is 0 or 1.
    let constraint_42_value = eval!(context, (sha256_bit_col80) * ((sha256_bit_col80) - (1)));
    acc.add_constraint(context, constraint_42_value);

    // bit is 0 or 1.
    let constraint_43_value = eval!(context, (sha256_bit_col81) * ((sha256_bit_col81) - (1)));
    acc.add_constraint(context, constraint_43_value);

    // bit is 0 or 1.
    let constraint_44_value = eval!(context, (sha256_bit_col82) * ((sha256_bit_col82) - (1)));
    acc.add_constraint(context, constraint_44_value);

    // bit is 0 or 1.
    let constraint_45_value = eval!(context, (sha256_bit_col83) * ((sha256_bit_col83) - (1)));
    acc.add_constraint(context, constraint_45_value);

    // bit is 0 or 1.
    let constraint_46_value = eval!(context, (sha256_bit_col84) * ((sha256_bit_col84) - (1)));
    acc.add_constraint(context, constraint_46_value);

    // bit is 0 or 1.
    let constraint_47_value = eval!(context, (sha256_bit_col85) * ((sha256_bit_col85) - (1)));
    acc.add_constraint(context, constraint_47_value);

    // bit is 0 or 1.
    let constraint_48_value = eval!(context, (sha256_bit_col86) * ((sha256_bit_col86) - (1)));
    acc.add_constraint(context, constraint_48_value);

    // bit is 0 or 1.
    let constraint_49_value = eval!(context, (sha256_bit_col87) * ((sha256_bit_col87) - (1)));
    acc.add_constraint(context, constraint_49_value);

    // bit is 0 or 1.
    let constraint_50_value = eval!(context, (sha256_bit_col88) * ((sha256_bit_col88) - (1)));
    acc.add_constraint(context, constraint_50_value);

    // bit is 0 or 1.
    let constraint_51_value = eval!(context, (sha256_bit_col89) * ((sha256_bit_col89) - (1)));
    acc.add_constraint(context, constraint_51_value);

    // bit is 0 or 1.
    let constraint_52_value = eval!(context, (sha256_bit_col90) * ((sha256_bit_col90) - (1)));
    acc.add_constraint(context, constraint_52_value);

    // bit is 0 or 1.
    let constraint_53_value = eval!(context, (sha256_bit_col91) * ((sha256_bit_col91) - (1)));
    acc.add_constraint(context, constraint_53_value);

    // bit is 0 or 1.
    let constraint_54_value = eval!(context, (sha256_bit_col92) * ((sha256_bit_col92) - (1)));
    acc.add_constraint(context, constraint_54_value);

    // bit is 0 or 1.
    let constraint_55_value = eval!(context, (sha256_bit_col93) * ((sha256_bit_col93) - (1)));
    acc.add_constraint(context, constraint_55_value);

    // bit is 0 or 1.
    let constraint_56_value = eval!(context, (sha256_bit_col94) * ((sha256_bit_col94) - (1)));
    acc.add_constraint(context, constraint_56_value);

    // bit is 0 or 1.
    let constraint_57_value = eval!(context, (sha256_bit_col95) * ((sha256_bit_col95) - (1)));
    acc.add_constraint(context, constraint_57_value);

    // bit is 0 or 1.
    let constraint_58_value = eval!(context, (sha256_bit_col96) * ((sha256_bit_col96) - (1)));
    acc.add_constraint(context, constraint_58_value);

    // bit is 0 or 1.
    let constraint_59_value = eval!(context, (sha256_bit_col97) * ((sha256_bit_col97) - (1)));
    acc.add_constraint(context, constraint_59_value);

    // bit is 0 or 1.
    let constraint_60_value = eval!(context, (sha256_bit_col98) * ((sha256_bit_col98) - (1)));
    acc.add_constraint(context, constraint_60_value);

    // bit is 0 or 1.
    let constraint_61_value = eval!(context, (sha256_bit_col99) * ((sha256_bit_col99) - (1)));
    acc.add_constraint(context, constraint_61_value);

    // bit is 0 or 1.
    let constraint_62_value = eval!(context, (sha256_bit_col100) * ((sha256_bit_col100) - (1)));
    acc.add_constraint(context, constraint_62_value);

    // bit is 0 or 1.
    let constraint_63_value = eval!(context, (sha256_bit_col101) * ((sha256_bit_col101) - (1)));
    acc.add_constraint(context, constraint_63_value);

    // bit is 0 or 1.
    let constraint_64_value = eval!(context, (sha256_bit_col102) * ((sha256_bit_col102) - (1)));
    acc.add_constraint(context, constraint_64_value);

    // bit is 0 or 1.
    let constraint_65_value = eval!(context, (sha256_bit_col103) * ((sha256_bit_col103) - (1)));
    acc.add_constraint(context, constraint_65_value);

    // low limb recomposition.
    let constraint_66_value = eval!(
        context,
        (input_state_in_1_limb_0_col2)
            - ((((((((((((((((sha256_bit_col72) + ((sha256_bit_col73) * (2)))
                + ((sha256_bit_col74) * (4)))
                + ((sha256_bit_col75) * (8)))
                + ((sha256_bit_col76) * (16)))
                + ((sha256_bit_col77) * (32)))
                + ((sha256_bit_col78) * (64)))
                + ((sha256_bit_col79) * (128)))
                + ((sha256_bit_col80) * (256)))
                + ((sha256_bit_col81) * (512)))
                + ((sha256_bit_col82) * (1024)))
                + ((sha256_bit_col83) * (2048)))
                + ((sha256_bit_col84) * (4096)))
                + ((sha256_bit_col85) * (8192)))
                + ((sha256_bit_col86) * (16384)))
                + ((sha256_bit_col87) * (32768)))
    );
    acc.add_constraint(context, constraint_66_value);

    // high limb recomposition.
    let constraint_67_value = eval!(
        context,
        (input_state_in_1_limb_1_col3)
            - ((((((((((((((((sha256_bit_col88) + ((sha256_bit_col89) * (2)))
                + ((sha256_bit_col90) * (4)))
                + ((sha256_bit_col91) * (8)))
                + ((sha256_bit_col92) * (16)))
                + ((sha256_bit_col93) * (32)))
                + ((sha256_bit_col94) * (64)))
                + ((sha256_bit_col95) * (128)))
                + ((sha256_bit_col96) * (256)))
                + ((sha256_bit_col97) * (512)))
                + ((sha256_bit_col98) * (1024)))
                + ((sha256_bit_col99) * (2048)))
                + ((sha256_bit_col100) * (4096)))
                + ((sha256_bit_col101) * (8192)))
                + ((sha256_bit_col102) * (16384)))
                + ((sha256_bit_col103) * (32768)))
    );
    acc.add_constraint(context, constraint_67_value);

    // bit is 0 or 1.
    let constraint_68_value = eval!(context, (sha256_bit_col104) * ((sha256_bit_col104) - (1)));
    acc.add_constraint(context, constraint_68_value);

    // bit is 0 or 1.
    let constraint_69_value = eval!(context, (sha256_bit_col105) * ((sha256_bit_col105) - (1)));
    acc.add_constraint(context, constraint_69_value);

    // bit is 0 or 1.
    let constraint_70_value = eval!(context, (sha256_bit_col106) * ((sha256_bit_col106) - (1)));
    acc.add_constraint(context, constraint_70_value);

    // bit is 0 or 1.
    let constraint_71_value = eval!(context, (sha256_bit_col107) * ((sha256_bit_col107) - (1)));
    acc.add_constraint(context, constraint_71_value);

    // bit is 0 or 1.
    let constraint_72_value = eval!(context, (sha256_bit_col108) * ((sha256_bit_col108) - (1)));
    acc.add_constraint(context, constraint_72_value);

    // bit is 0 or 1.
    let constraint_73_value = eval!(context, (sha256_bit_col109) * ((sha256_bit_col109) - (1)));
    acc.add_constraint(context, constraint_73_value);

    // bit is 0 or 1.
    let constraint_74_value = eval!(context, (sha256_bit_col110) * ((sha256_bit_col110) - (1)));
    acc.add_constraint(context, constraint_74_value);

    // bit is 0 or 1.
    let constraint_75_value = eval!(context, (sha256_bit_col111) * ((sha256_bit_col111) - (1)));
    acc.add_constraint(context, constraint_75_value);

    // bit is 0 or 1.
    let constraint_76_value = eval!(context, (sha256_bit_col112) * ((sha256_bit_col112) - (1)));
    acc.add_constraint(context, constraint_76_value);

    // bit is 0 or 1.
    let constraint_77_value = eval!(context, (sha256_bit_col113) * ((sha256_bit_col113) - (1)));
    acc.add_constraint(context, constraint_77_value);

    // bit is 0 or 1.
    let constraint_78_value = eval!(context, (sha256_bit_col114) * ((sha256_bit_col114) - (1)));
    acc.add_constraint(context, constraint_78_value);

    // bit is 0 or 1.
    let constraint_79_value = eval!(context, (sha256_bit_col115) * ((sha256_bit_col115) - (1)));
    acc.add_constraint(context, constraint_79_value);

    // bit is 0 or 1.
    let constraint_80_value = eval!(context, (sha256_bit_col116) * ((sha256_bit_col116) - (1)));
    acc.add_constraint(context, constraint_80_value);

    // bit is 0 or 1.
    let constraint_81_value = eval!(context, (sha256_bit_col117) * ((sha256_bit_col117) - (1)));
    acc.add_constraint(context, constraint_81_value);

    // bit is 0 or 1.
    let constraint_82_value = eval!(context, (sha256_bit_col118) * ((sha256_bit_col118) - (1)));
    acc.add_constraint(context, constraint_82_value);

    // bit is 0 or 1.
    let constraint_83_value = eval!(context, (sha256_bit_col119) * ((sha256_bit_col119) - (1)));
    acc.add_constraint(context, constraint_83_value);

    // bit is 0 or 1.
    let constraint_84_value = eval!(context, (sha256_bit_col120) * ((sha256_bit_col120) - (1)));
    acc.add_constraint(context, constraint_84_value);

    // bit is 0 or 1.
    let constraint_85_value = eval!(context, (sha256_bit_col121) * ((sha256_bit_col121) - (1)));
    acc.add_constraint(context, constraint_85_value);

    // bit is 0 or 1.
    let constraint_86_value = eval!(context, (sha256_bit_col122) * ((sha256_bit_col122) - (1)));
    acc.add_constraint(context, constraint_86_value);

    // bit is 0 or 1.
    let constraint_87_value = eval!(context, (sha256_bit_col123) * ((sha256_bit_col123) - (1)));
    acc.add_constraint(context, constraint_87_value);

    // bit is 0 or 1.
    let constraint_88_value = eval!(context, (sha256_bit_col124) * ((sha256_bit_col124) - (1)));
    acc.add_constraint(context, constraint_88_value);

    // bit is 0 or 1.
    let constraint_89_value = eval!(context, (sha256_bit_col125) * ((sha256_bit_col125) - (1)));
    acc.add_constraint(context, constraint_89_value);

    // bit is 0 or 1.
    let constraint_90_value = eval!(context, (sha256_bit_col126) * ((sha256_bit_col126) - (1)));
    acc.add_constraint(context, constraint_90_value);

    // bit is 0 or 1.
    let constraint_91_value = eval!(context, (sha256_bit_col127) * ((sha256_bit_col127) - (1)));
    acc.add_constraint(context, constraint_91_value);

    // bit is 0 or 1.
    let constraint_92_value = eval!(context, (sha256_bit_col128) * ((sha256_bit_col128) - (1)));
    acc.add_constraint(context, constraint_92_value);

    // bit is 0 or 1.
    let constraint_93_value = eval!(context, (sha256_bit_col129) * ((sha256_bit_col129) - (1)));
    acc.add_constraint(context, constraint_93_value);

    // bit is 0 or 1.
    let constraint_94_value = eval!(context, (sha256_bit_col130) * ((sha256_bit_col130) - (1)));
    acc.add_constraint(context, constraint_94_value);

    // bit is 0 or 1.
    let constraint_95_value = eval!(context, (sha256_bit_col131) * ((sha256_bit_col131) - (1)));
    acc.add_constraint(context, constraint_95_value);

    // bit is 0 or 1.
    let constraint_96_value = eval!(context, (sha256_bit_col132) * ((sha256_bit_col132) - (1)));
    acc.add_constraint(context, constraint_96_value);

    // bit is 0 or 1.
    let constraint_97_value = eval!(context, (sha256_bit_col133) * ((sha256_bit_col133) - (1)));
    acc.add_constraint(context, constraint_97_value);

    // bit is 0 or 1.
    let constraint_98_value = eval!(context, (sha256_bit_col134) * ((sha256_bit_col134) - (1)));
    acc.add_constraint(context, constraint_98_value);

    // bit is 0 or 1.
    let constraint_99_value = eval!(context, (sha256_bit_col135) * ((sha256_bit_col135) - (1)));
    acc.add_constraint(context, constraint_99_value);

    // low limb recomposition.
    let constraint_100_value = eval!(
        context,
        (input_state_in_2_limb_0_col4)
            - ((((((((((((((((sha256_bit_col104) + ((sha256_bit_col105) * (2)))
                + ((sha256_bit_col106) * (4)))
                + ((sha256_bit_col107) * (8)))
                + ((sha256_bit_col108) * (16)))
                + ((sha256_bit_col109) * (32)))
                + ((sha256_bit_col110) * (64)))
                + ((sha256_bit_col111) * (128)))
                + ((sha256_bit_col112) * (256)))
                + ((sha256_bit_col113) * (512)))
                + ((sha256_bit_col114) * (1024)))
                + ((sha256_bit_col115) * (2048)))
                + ((sha256_bit_col116) * (4096)))
                + ((sha256_bit_col117) * (8192)))
                + ((sha256_bit_col118) * (16384)))
                + ((sha256_bit_col119) * (32768)))
    );
    acc.add_constraint(context, constraint_100_value);

    // high limb recomposition.
    let constraint_101_value = eval!(
        context,
        (input_state_in_2_limb_1_col5)
            - ((((((((((((((((sha256_bit_col120) + ((sha256_bit_col121) * (2)))
                + ((sha256_bit_col122) * (4)))
                + ((sha256_bit_col123) * (8)))
                + ((sha256_bit_col124) * (16)))
                + ((sha256_bit_col125) * (32)))
                + ((sha256_bit_col126) * (64)))
                + ((sha256_bit_col127) * (128)))
                + ((sha256_bit_col128) * (256)))
                + ((sha256_bit_col129) * (512)))
                + ((sha256_bit_col130) * (1024)))
                + ((sha256_bit_col131) * (2048)))
                + ((sha256_bit_col132) * (4096)))
                + ((sha256_bit_col133) * (8192)))
                + ((sha256_bit_col134) * (16384)))
                + ((sha256_bit_col135) * (32768)))
    );
    acc.add_constraint(context, constraint_101_value);

    // bit is 0 or 1.
    let constraint_102_value = eval!(context, (sha256_bit_col136) * ((sha256_bit_col136) - (1)));
    acc.add_constraint(context, constraint_102_value);

    // bit is 0 or 1.
    let constraint_103_value = eval!(context, (sha256_bit_col137) * ((sha256_bit_col137) - (1)));
    acc.add_constraint(context, constraint_103_value);

    // bit is 0 or 1.
    let constraint_104_value = eval!(context, (sha256_bit_col138) * ((sha256_bit_col138) - (1)));
    acc.add_constraint(context, constraint_104_value);

    // bit is 0 or 1.
    let constraint_105_value = eval!(context, (sha256_bit_col139) * ((sha256_bit_col139) - (1)));
    acc.add_constraint(context, constraint_105_value);

    // bit is 0 or 1.
    let constraint_106_value = eval!(context, (sha256_bit_col140) * ((sha256_bit_col140) - (1)));
    acc.add_constraint(context, constraint_106_value);

    // bit is 0 or 1.
    let constraint_107_value = eval!(context, (sha256_bit_col141) * ((sha256_bit_col141) - (1)));
    acc.add_constraint(context, constraint_107_value);

    // bit is 0 or 1.
    let constraint_108_value = eval!(context, (sha256_bit_col142) * ((sha256_bit_col142) - (1)));
    acc.add_constraint(context, constraint_108_value);

    // bit is 0 or 1.
    let constraint_109_value = eval!(context, (sha256_bit_col143) * ((sha256_bit_col143) - (1)));
    acc.add_constraint(context, constraint_109_value);

    // bit is 0 or 1.
    let constraint_110_value = eval!(context, (sha256_bit_col144) * ((sha256_bit_col144) - (1)));
    acc.add_constraint(context, constraint_110_value);

    // bit is 0 or 1.
    let constraint_111_value = eval!(context, (sha256_bit_col145) * ((sha256_bit_col145) - (1)));
    acc.add_constraint(context, constraint_111_value);

    // bit is 0 or 1.
    let constraint_112_value = eval!(context, (sha256_bit_col146) * ((sha256_bit_col146) - (1)));
    acc.add_constraint(context, constraint_112_value);

    // bit is 0 or 1.
    let constraint_113_value = eval!(context, (sha256_bit_col147) * ((sha256_bit_col147) - (1)));
    acc.add_constraint(context, constraint_113_value);

    // bit is 0 or 1.
    let constraint_114_value = eval!(context, (sha256_bit_col148) * ((sha256_bit_col148) - (1)));
    acc.add_constraint(context, constraint_114_value);

    // bit is 0 or 1.
    let constraint_115_value = eval!(context, (sha256_bit_col149) * ((sha256_bit_col149) - (1)));
    acc.add_constraint(context, constraint_115_value);

    // bit is 0 or 1.
    let constraint_116_value = eval!(context, (sha256_bit_col150) * ((sha256_bit_col150) - (1)));
    acc.add_constraint(context, constraint_116_value);

    // bit is 0 or 1.
    let constraint_117_value = eval!(context, (sha256_bit_col151) * ((sha256_bit_col151) - (1)));
    acc.add_constraint(context, constraint_117_value);

    // bit is 0 or 1.
    let constraint_118_value = eval!(context, (sha256_bit_col152) * ((sha256_bit_col152) - (1)));
    acc.add_constraint(context, constraint_118_value);

    // bit is 0 or 1.
    let constraint_119_value = eval!(context, (sha256_bit_col153) * ((sha256_bit_col153) - (1)));
    acc.add_constraint(context, constraint_119_value);

    // bit is 0 or 1.
    let constraint_120_value = eval!(context, (sha256_bit_col154) * ((sha256_bit_col154) - (1)));
    acc.add_constraint(context, constraint_120_value);

    // bit is 0 or 1.
    let constraint_121_value = eval!(context, (sha256_bit_col155) * ((sha256_bit_col155) - (1)));
    acc.add_constraint(context, constraint_121_value);

    // bit is 0 or 1.
    let constraint_122_value = eval!(context, (sha256_bit_col156) * ((sha256_bit_col156) - (1)));
    acc.add_constraint(context, constraint_122_value);

    // bit is 0 or 1.
    let constraint_123_value = eval!(context, (sha256_bit_col157) * ((sha256_bit_col157) - (1)));
    acc.add_constraint(context, constraint_123_value);

    // bit is 0 or 1.
    let constraint_124_value = eval!(context, (sha256_bit_col158) * ((sha256_bit_col158) - (1)));
    acc.add_constraint(context, constraint_124_value);

    // bit is 0 or 1.
    let constraint_125_value = eval!(context, (sha256_bit_col159) * ((sha256_bit_col159) - (1)));
    acc.add_constraint(context, constraint_125_value);

    // bit is 0 or 1.
    let constraint_126_value = eval!(context, (sha256_bit_col160) * ((sha256_bit_col160) - (1)));
    acc.add_constraint(context, constraint_126_value);

    // bit is 0 or 1.
    let constraint_127_value = eval!(context, (sha256_bit_col161) * ((sha256_bit_col161) - (1)));
    acc.add_constraint(context, constraint_127_value);

    // bit is 0 or 1.
    let constraint_128_value = eval!(context, (sha256_bit_col162) * ((sha256_bit_col162) - (1)));
    acc.add_constraint(context, constraint_128_value);

    // bit is 0 or 1.
    let constraint_129_value = eval!(context, (sha256_bit_col163) * ((sha256_bit_col163) - (1)));
    acc.add_constraint(context, constraint_129_value);

    // bit is 0 or 1.
    let constraint_130_value = eval!(context, (sha256_bit_col164) * ((sha256_bit_col164) - (1)));
    acc.add_constraint(context, constraint_130_value);

    // bit is 0 or 1.
    let constraint_131_value = eval!(context, (sha256_bit_col165) * ((sha256_bit_col165) - (1)));
    acc.add_constraint(context, constraint_131_value);

    // bit is 0 or 1.
    let constraint_132_value = eval!(context, (sha256_bit_col166) * ((sha256_bit_col166) - (1)));
    acc.add_constraint(context, constraint_132_value);

    // bit is 0 or 1.
    let constraint_133_value = eval!(context, (sha256_bit_col167) * ((sha256_bit_col167) - (1)));
    acc.add_constraint(context, constraint_133_value);

    // low limb recomposition.
    let constraint_134_value = eval!(
        context,
        (input_state_in_4_limb_0_col8)
            - ((((((((((((((((sha256_bit_col136) + ((sha256_bit_col137) * (2)))
                + ((sha256_bit_col138) * (4)))
                + ((sha256_bit_col139) * (8)))
                + ((sha256_bit_col140) * (16)))
                + ((sha256_bit_col141) * (32)))
                + ((sha256_bit_col142) * (64)))
                + ((sha256_bit_col143) * (128)))
                + ((sha256_bit_col144) * (256)))
                + ((sha256_bit_col145) * (512)))
                + ((sha256_bit_col146) * (1024)))
                + ((sha256_bit_col147) * (2048)))
                + ((sha256_bit_col148) * (4096)))
                + ((sha256_bit_col149) * (8192)))
                + ((sha256_bit_col150) * (16384)))
                + ((sha256_bit_col151) * (32768)))
    );
    acc.add_constraint(context, constraint_134_value);

    // high limb recomposition.
    let constraint_135_value = eval!(
        context,
        (input_state_in_4_limb_1_col9)
            - ((((((((((((((((sha256_bit_col152) + ((sha256_bit_col153) * (2)))
                + ((sha256_bit_col154) * (4)))
                + ((sha256_bit_col155) * (8)))
                + ((sha256_bit_col156) * (16)))
                + ((sha256_bit_col157) * (32)))
                + ((sha256_bit_col158) * (64)))
                + ((sha256_bit_col159) * (128)))
                + ((sha256_bit_col160) * (256)))
                + ((sha256_bit_col161) * (512)))
                + ((sha256_bit_col162) * (1024)))
                + ((sha256_bit_col163) * (2048)))
                + ((sha256_bit_col164) * (4096)))
                + ((sha256_bit_col165) * (8192)))
                + ((sha256_bit_col166) * (16384)))
                + ((sha256_bit_col167) * (32768)))
    );
    acc.add_constraint(context, constraint_135_value);

    // bit is 0 or 1.
    let constraint_136_value = eval!(context, (sha256_bit_col168) * ((sha256_bit_col168) - (1)));
    acc.add_constraint(context, constraint_136_value);

    // bit is 0 or 1.
    let constraint_137_value = eval!(context, (sha256_bit_col169) * ((sha256_bit_col169) - (1)));
    acc.add_constraint(context, constraint_137_value);

    // bit is 0 or 1.
    let constraint_138_value = eval!(context, (sha256_bit_col170) * ((sha256_bit_col170) - (1)));
    acc.add_constraint(context, constraint_138_value);

    // bit is 0 or 1.
    let constraint_139_value = eval!(context, (sha256_bit_col171) * ((sha256_bit_col171) - (1)));
    acc.add_constraint(context, constraint_139_value);

    // bit is 0 or 1.
    let constraint_140_value = eval!(context, (sha256_bit_col172) * ((sha256_bit_col172) - (1)));
    acc.add_constraint(context, constraint_140_value);

    // bit is 0 or 1.
    let constraint_141_value = eval!(context, (sha256_bit_col173) * ((sha256_bit_col173) - (1)));
    acc.add_constraint(context, constraint_141_value);

    // bit is 0 or 1.
    let constraint_142_value = eval!(context, (sha256_bit_col174) * ((sha256_bit_col174) - (1)));
    acc.add_constraint(context, constraint_142_value);

    // bit is 0 or 1.
    let constraint_143_value = eval!(context, (sha256_bit_col175) * ((sha256_bit_col175) - (1)));
    acc.add_constraint(context, constraint_143_value);

    // bit is 0 or 1.
    let constraint_144_value = eval!(context, (sha256_bit_col176) * ((sha256_bit_col176) - (1)));
    acc.add_constraint(context, constraint_144_value);

    // bit is 0 or 1.
    let constraint_145_value = eval!(context, (sha256_bit_col177) * ((sha256_bit_col177) - (1)));
    acc.add_constraint(context, constraint_145_value);

    // bit is 0 or 1.
    let constraint_146_value = eval!(context, (sha256_bit_col178) * ((sha256_bit_col178) - (1)));
    acc.add_constraint(context, constraint_146_value);

    // bit is 0 or 1.
    let constraint_147_value = eval!(context, (sha256_bit_col179) * ((sha256_bit_col179) - (1)));
    acc.add_constraint(context, constraint_147_value);

    // bit is 0 or 1.
    let constraint_148_value = eval!(context, (sha256_bit_col180) * ((sha256_bit_col180) - (1)));
    acc.add_constraint(context, constraint_148_value);

    // bit is 0 or 1.
    let constraint_149_value = eval!(context, (sha256_bit_col181) * ((sha256_bit_col181) - (1)));
    acc.add_constraint(context, constraint_149_value);

    // bit is 0 or 1.
    let constraint_150_value = eval!(context, (sha256_bit_col182) * ((sha256_bit_col182) - (1)));
    acc.add_constraint(context, constraint_150_value);

    // bit is 0 or 1.
    let constraint_151_value = eval!(context, (sha256_bit_col183) * ((sha256_bit_col183) - (1)));
    acc.add_constraint(context, constraint_151_value);

    // bit is 0 or 1.
    let constraint_152_value = eval!(context, (sha256_bit_col184) * ((sha256_bit_col184) - (1)));
    acc.add_constraint(context, constraint_152_value);

    // bit is 0 or 1.
    let constraint_153_value = eval!(context, (sha256_bit_col185) * ((sha256_bit_col185) - (1)));
    acc.add_constraint(context, constraint_153_value);

    // bit is 0 or 1.
    let constraint_154_value = eval!(context, (sha256_bit_col186) * ((sha256_bit_col186) - (1)));
    acc.add_constraint(context, constraint_154_value);

    // bit is 0 or 1.
    let constraint_155_value = eval!(context, (sha256_bit_col187) * ((sha256_bit_col187) - (1)));
    acc.add_constraint(context, constraint_155_value);

    // bit is 0 or 1.
    let constraint_156_value = eval!(context, (sha256_bit_col188) * ((sha256_bit_col188) - (1)));
    acc.add_constraint(context, constraint_156_value);

    // bit is 0 or 1.
    let constraint_157_value = eval!(context, (sha256_bit_col189) * ((sha256_bit_col189) - (1)));
    acc.add_constraint(context, constraint_157_value);

    // bit is 0 or 1.
    let constraint_158_value = eval!(context, (sha256_bit_col190) * ((sha256_bit_col190) - (1)));
    acc.add_constraint(context, constraint_158_value);

    // bit is 0 or 1.
    let constraint_159_value = eval!(context, (sha256_bit_col191) * ((sha256_bit_col191) - (1)));
    acc.add_constraint(context, constraint_159_value);

    // bit is 0 or 1.
    let constraint_160_value = eval!(context, (sha256_bit_col192) * ((sha256_bit_col192) - (1)));
    acc.add_constraint(context, constraint_160_value);

    // bit is 0 or 1.
    let constraint_161_value = eval!(context, (sha256_bit_col193) * ((sha256_bit_col193) - (1)));
    acc.add_constraint(context, constraint_161_value);

    // bit is 0 or 1.
    let constraint_162_value = eval!(context, (sha256_bit_col194) * ((sha256_bit_col194) - (1)));
    acc.add_constraint(context, constraint_162_value);

    // bit is 0 or 1.
    let constraint_163_value = eval!(context, (sha256_bit_col195) * ((sha256_bit_col195) - (1)));
    acc.add_constraint(context, constraint_163_value);

    // bit is 0 or 1.
    let constraint_164_value = eval!(context, (sha256_bit_col196) * ((sha256_bit_col196) - (1)));
    acc.add_constraint(context, constraint_164_value);

    // bit is 0 or 1.
    let constraint_165_value = eval!(context, (sha256_bit_col197) * ((sha256_bit_col197) - (1)));
    acc.add_constraint(context, constraint_165_value);

    // bit is 0 or 1.
    let constraint_166_value = eval!(context, (sha256_bit_col198) * ((sha256_bit_col198) - (1)));
    acc.add_constraint(context, constraint_166_value);

    // bit is 0 or 1.
    let constraint_167_value = eval!(context, (sha256_bit_col199) * ((sha256_bit_col199) - (1)));
    acc.add_constraint(context, constraint_167_value);

    // low limb recomposition.
    let constraint_168_value = eval!(
        context,
        (input_state_in_5_limb_0_col10)
            - ((((((((((((((((sha256_bit_col168) + ((sha256_bit_col169) * (2)))
                + ((sha256_bit_col170) * (4)))
                + ((sha256_bit_col171) * (8)))
                + ((sha256_bit_col172) * (16)))
                + ((sha256_bit_col173) * (32)))
                + ((sha256_bit_col174) * (64)))
                + ((sha256_bit_col175) * (128)))
                + ((sha256_bit_col176) * (256)))
                + ((sha256_bit_col177) * (512)))
                + ((sha256_bit_col178) * (1024)))
                + ((sha256_bit_col179) * (2048)))
                + ((sha256_bit_col180) * (4096)))
                + ((sha256_bit_col181) * (8192)))
                + ((sha256_bit_col182) * (16384)))
                + ((sha256_bit_col183) * (32768)))
    );
    acc.add_constraint(context, constraint_168_value);

    // high limb recomposition.
    let constraint_169_value = eval!(
        context,
        (input_state_in_5_limb_1_col11)
            - ((((((((((((((((sha256_bit_col184) + ((sha256_bit_col185) * (2)))
                + ((sha256_bit_col186) * (4)))
                + ((sha256_bit_col187) * (8)))
                + ((sha256_bit_col188) * (16)))
                + ((sha256_bit_col189) * (32)))
                + ((sha256_bit_col190) * (64)))
                + ((sha256_bit_col191) * (128)))
                + ((sha256_bit_col192) * (256)))
                + ((sha256_bit_col193) * (512)))
                + ((sha256_bit_col194) * (1024)))
                + ((sha256_bit_col195) * (2048)))
                + ((sha256_bit_col196) * (4096)))
                + ((sha256_bit_col197) * (8192)))
                + ((sha256_bit_col198) * (16384)))
                + ((sha256_bit_col199) * (32768)))
    );
    acc.add_constraint(context, constraint_169_value);

    // bit is 0 or 1.
    let constraint_170_value = eval!(context, (sha256_bit_col200) * ((sha256_bit_col200) - (1)));
    acc.add_constraint(context, constraint_170_value);

    // bit is 0 or 1.
    let constraint_171_value = eval!(context, (sha256_bit_col201) * ((sha256_bit_col201) - (1)));
    acc.add_constraint(context, constraint_171_value);

    // bit is 0 or 1.
    let constraint_172_value = eval!(context, (sha256_bit_col202) * ((sha256_bit_col202) - (1)));
    acc.add_constraint(context, constraint_172_value);

    // bit is 0 or 1.
    let constraint_173_value = eval!(context, (sha256_bit_col203) * ((sha256_bit_col203) - (1)));
    acc.add_constraint(context, constraint_173_value);

    // bit is 0 or 1.
    let constraint_174_value = eval!(context, (sha256_bit_col204) * ((sha256_bit_col204) - (1)));
    acc.add_constraint(context, constraint_174_value);

    // bit is 0 or 1.
    let constraint_175_value = eval!(context, (sha256_bit_col205) * ((sha256_bit_col205) - (1)));
    acc.add_constraint(context, constraint_175_value);

    // bit is 0 or 1.
    let constraint_176_value = eval!(context, (sha256_bit_col206) * ((sha256_bit_col206) - (1)));
    acc.add_constraint(context, constraint_176_value);

    // bit is 0 or 1.
    let constraint_177_value = eval!(context, (sha256_bit_col207) * ((sha256_bit_col207) - (1)));
    acc.add_constraint(context, constraint_177_value);

    // bit is 0 or 1.
    let constraint_178_value = eval!(context, (sha256_bit_col208) * ((sha256_bit_col208) - (1)));
    acc.add_constraint(context, constraint_178_value);

    // bit is 0 or 1.
    let constraint_179_value = eval!(context, (sha256_bit_col209) * ((sha256_bit_col209) - (1)));
    acc.add_constraint(context, constraint_179_value);

    // bit is 0 or 1.
    let constraint_180_value = eval!(context, (sha256_bit_col210) * ((sha256_bit_col210) - (1)));
    acc.add_constraint(context, constraint_180_value);

    // bit is 0 or 1.
    let constraint_181_value = eval!(context, (sha256_bit_col211) * ((sha256_bit_col211) - (1)));
    acc.add_constraint(context, constraint_181_value);

    // bit is 0 or 1.
    let constraint_182_value = eval!(context, (sha256_bit_col212) * ((sha256_bit_col212) - (1)));
    acc.add_constraint(context, constraint_182_value);

    // bit is 0 or 1.
    let constraint_183_value = eval!(context, (sha256_bit_col213) * ((sha256_bit_col213) - (1)));
    acc.add_constraint(context, constraint_183_value);

    // bit is 0 or 1.
    let constraint_184_value = eval!(context, (sha256_bit_col214) * ((sha256_bit_col214) - (1)));
    acc.add_constraint(context, constraint_184_value);

    // bit is 0 or 1.
    let constraint_185_value = eval!(context, (sha256_bit_col215) * ((sha256_bit_col215) - (1)));
    acc.add_constraint(context, constraint_185_value);

    // bit is 0 or 1.
    let constraint_186_value = eval!(context, (sha256_bit_col216) * ((sha256_bit_col216) - (1)));
    acc.add_constraint(context, constraint_186_value);

    // bit is 0 or 1.
    let constraint_187_value = eval!(context, (sha256_bit_col217) * ((sha256_bit_col217) - (1)));
    acc.add_constraint(context, constraint_187_value);

    // bit is 0 or 1.
    let constraint_188_value = eval!(context, (sha256_bit_col218) * ((sha256_bit_col218) - (1)));
    acc.add_constraint(context, constraint_188_value);

    // bit is 0 or 1.
    let constraint_189_value = eval!(context, (sha256_bit_col219) * ((sha256_bit_col219) - (1)));
    acc.add_constraint(context, constraint_189_value);

    // bit is 0 or 1.
    let constraint_190_value = eval!(context, (sha256_bit_col220) * ((sha256_bit_col220) - (1)));
    acc.add_constraint(context, constraint_190_value);

    // bit is 0 or 1.
    let constraint_191_value = eval!(context, (sha256_bit_col221) * ((sha256_bit_col221) - (1)));
    acc.add_constraint(context, constraint_191_value);

    // bit is 0 or 1.
    let constraint_192_value = eval!(context, (sha256_bit_col222) * ((sha256_bit_col222) - (1)));
    acc.add_constraint(context, constraint_192_value);

    // bit is 0 or 1.
    let constraint_193_value = eval!(context, (sha256_bit_col223) * ((sha256_bit_col223) - (1)));
    acc.add_constraint(context, constraint_193_value);

    // bit is 0 or 1.
    let constraint_194_value = eval!(context, (sha256_bit_col224) * ((sha256_bit_col224) - (1)));
    acc.add_constraint(context, constraint_194_value);

    // bit is 0 or 1.
    let constraint_195_value = eval!(context, (sha256_bit_col225) * ((sha256_bit_col225) - (1)));
    acc.add_constraint(context, constraint_195_value);

    // bit is 0 or 1.
    let constraint_196_value = eval!(context, (sha256_bit_col226) * ((sha256_bit_col226) - (1)));
    acc.add_constraint(context, constraint_196_value);

    // bit is 0 or 1.
    let constraint_197_value = eval!(context, (sha256_bit_col227) * ((sha256_bit_col227) - (1)));
    acc.add_constraint(context, constraint_197_value);

    // bit is 0 or 1.
    let constraint_198_value = eval!(context, (sha256_bit_col228) * ((sha256_bit_col228) - (1)));
    acc.add_constraint(context, constraint_198_value);

    // bit is 0 or 1.
    let constraint_199_value = eval!(context, (sha256_bit_col229) * ((sha256_bit_col229) - (1)));
    acc.add_constraint(context, constraint_199_value);

    // bit is 0 or 1.
    let constraint_200_value = eval!(context, (sha256_bit_col230) * ((sha256_bit_col230) - (1)));
    acc.add_constraint(context, constraint_200_value);

    // bit is 0 or 1.
    let constraint_201_value = eval!(context, (sha256_bit_col231) * ((sha256_bit_col231) - (1)));
    acc.add_constraint(context, constraint_201_value);

    // low limb recomposition.
    let constraint_202_value = eval!(
        context,
        (input_state_in_6_limb_0_col12)
            - ((((((((((((((((sha256_bit_col200) + ((sha256_bit_col201) * (2)))
                + ((sha256_bit_col202) * (4)))
                + ((sha256_bit_col203) * (8)))
                + ((sha256_bit_col204) * (16)))
                + ((sha256_bit_col205) * (32)))
                + ((sha256_bit_col206) * (64)))
                + ((sha256_bit_col207) * (128)))
                + ((sha256_bit_col208) * (256)))
                + ((sha256_bit_col209) * (512)))
                + ((sha256_bit_col210) * (1024)))
                + ((sha256_bit_col211) * (2048)))
                + ((sha256_bit_col212) * (4096)))
                + ((sha256_bit_col213) * (8192)))
                + ((sha256_bit_col214) * (16384)))
                + ((sha256_bit_col215) * (32768)))
    );
    acc.add_constraint(context, constraint_202_value);

    // high limb recomposition.
    let constraint_203_value = eval!(
        context,
        (input_state_in_6_limb_1_col13)
            - ((((((((((((((((sha256_bit_col216) + ((sha256_bit_col217) * (2)))
                + ((sha256_bit_col218) * (4)))
                + ((sha256_bit_col219) * (8)))
                + ((sha256_bit_col220) * (16)))
                + ((sha256_bit_col221) * (32)))
                + ((sha256_bit_col222) * (64)))
                + ((sha256_bit_col223) * (128)))
                + ((sha256_bit_col224) * (256)))
                + ((sha256_bit_col225) * (512)))
                + ((sha256_bit_col226) * (1024)))
                + ((sha256_bit_col227) * (2048)))
                + ((sha256_bit_col228) * (4096)))
                + ((sha256_bit_col229) * (8192)))
                + ((sha256_bit_col230) * (16384)))
                + ((sha256_bit_col231) * (32768)))
    );
    acc.add_constraint(context, constraint_203_value);

    // bit is 0 or 1.
    let constraint_204_value = eval!(context, (sum_bit_col232) * ((sum_bit_col232) - (1)));
    acc.add_constraint(context, constraint_204_value);

    // bit is 0 or 1.
    let constraint_205_value = eval!(context, (sum_bit_col233) * ((sum_bit_col233) - (1)));
    acc.add_constraint(context, constraint_205_value);

    // bit is 0 or 1.
    let constraint_206_value = eval!(context, (sum_bit_col234) * ((sum_bit_col234) - (1)));
    acc.add_constraint(context, constraint_206_value);

    // bit is 0 or 1.
    let constraint_207_value = eval!(context, (sum_bit_col235) * ((sum_bit_col235) - (1)));
    acc.add_constraint(context, constraint_207_value);

    // bit is 0 or 1.
    let constraint_208_value = eval!(context, (sum_bit_col236) * ((sum_bit_col236) - (1)));
    acc.add_constraint(context, constraint_208_value);

    // bit is 0 or 1.
    let constraint_209_value = eval!(context, (sum_bit_col237) * ((sum_bit_col237) - (1)));
    acc.add_constraint(context, constraint_209_value);

    // bit is 0 or 1.
    let constraint_210_value = eval!(context, (sum_bit_col238) * ((sum_bit_col238) - (1)));
    acc.add_constraint(context, constraint_210_value);

    // bit is 0 or 1.
    let constraint_211_value = eval!(context, (sum_bit_col239) * ((sum_bit_col239) - (1)));
    acc.add_constraint(context, constraint_211_value);

    // bit is 0 or 1.
    let constraint_212_value = eval!(context, (sum_bit_col240) * ((sum_bit_col240) - (1)));
    acc.add_constraint(context, constraint_212_value);

    // bit is 0 or 1.
    let constraint_213_value = eval!(context, (sum_bit_col241) * ((sum_bit_col241) - (1)));
    acc.add_constraint(context, constraint_213_value);

    // bit is 0 or 1.
    let constraint_214_value = eval!(context, (sum_bit_col242) * ((sum_bit_col242) - (1)));
    acc.add_constraint(context, constraint_214_value);

    // bit is 0 or 1.
    let constraint_215_value = eval!(context, (sum_bit_col243) * ((sum_bit_col243) - (1)));
    acc.add_constraint(context, constraint_215_value);

    // bit is 0 or 1.
    let constraint_216_value = eval!(context, (sum_bit_col244) * ((sum_bit_col244) - (1)));
    acc.add_constraint(context, constraint_216_value);

    // bit is 0 or 1.
    let constraint_217_value = eval!(context, (sum_bit_col245) * ((sum_bit_col245) - (1)));
    acc.add_constraint(context, constraint_217_value);

    // bit is 0 or 1.
    let constraint_218_value = eval!(context, (sum_bit_col246) * ((sum_bit_col246) - (1)));
    acc.add_constraint(context, constraint_218_value);

    // bit is 0 or 1.
    let constraint_219_value = eval!(context, (sum_bit_col247) * ((sum_bit_col247) - (1)));
    acc.add_constraint(context, constraint_219_value);

    // bit is 0 or 1.
    let constraint_220_value =
        eval!(context, (carry_lo_bit_col248) * ((carry_lo_bit_col248) - (1)));
    acc.add_constraint(context, constraint_220_value);

    // bit is 0 or 1.
    let constraint_221_value =
        eval!(context, (carry_lo_bit_col249) * ((carry_lo_bit_col249) - (1)));
    acc.add_constraint(context, constraint_221_value);

    // bit is 0 or 1.
    let constraint_222_value =
        eval!(context, (carry_lo_bit_col250) * ((carry_lo_bit_col250) - (1)));
    acc.add_constraint(context, constraint_222_value);

    // sum low equation.
    let constraint_223_value = eval!(
        context,
        (((((((input_state_in_3_limb_0_col6) + (input_state_in_7_limb_0_col14))
            + ((((((((((((((((((((sha256_bit_col142) + (sha256_bit_col147))
                + (sha256_bit_col161))
                - ((2)
                    * ((((sha256_bit_col142) * (sha256_bit_col147))
                        + ((sha256_bit_col147) * (sha256_bit_col161)))
                        + ((sha256_bit_col161) * (sha256_bit_col142)))))
                + ((((4) * (sha256_bit_col142)) * (sha256_bit_col147))
                    * (sha256_bit_col161)))
                + ((((((sha256_bit_col143) + (sha256_bit_col148))
                    + (sha256_bit_col162))
                    - ((2)
                        * ((((sha256_bit_col143) * (sha256_bit_col148))
                            + ((sha256_bit_col148) * (sha256_bit_col162)))
                            + ((sha256_bit_col162) * (sha256_bit_col143)))))
                    + ((((4) * (sha256_bit_col143)) * (sha256_bit_col148))
                        * (sha256_bit_col162)))
                    * (2)))
                + ((((((sha256_bit_col144) + (sha256_bit_col149))
                    + (sha256_bit_col163))
                    - ((2)
                        * ((((sha256_bit_col144) * (sha256_bit_col149))
                            + ((sha256_bit_col149) * (sha256_bit_col163)))
                            + ((sha256_bit_col163) * (sha256_bit_col144)))))
                    + ((((4) * (sha256_bit_col144)) * (sha256_bit_col149))
                        * (sha256_bit_col163)))
                    * (4)))
                + ((((((sha256_bit_col145) + (sha256_bit_col150))
                    + (sha256_bit_col164))
                    - ((2)
                        * ((((sha256_bit_col145) * (sha256_bit_col150))
                            + ((sha256_bit_col150) * (sha256_bit_col164)))
                            + ((sha256_bit_col164) * (sha256_bit_col145)))))
                    + ((((4) * (sha256_bit_col145)) * (sha256_bit_col150))
                        * (sha256_bit_col164)))
                    * (8)))
                + ((((((sha256_bit_col146) + (sha256_bit_col151))
                    + (sha256_bit_col165))
                    - ((2)
                        * ((((sha256_bit_col146) * (sha256_bit_col151))
                            + ((sha256_bit_col151) * (sha256_bit_col165)))
                            + ((sha256_bit_col165) * (sha256_bit_col146)))))
                    + ((((4) * (sha256_bit_col146)) * (sha256_bit_col151))
                        * (sha256_bit_col165)))
                    * (16)))
                + ((((((sha256_bit_col147) + (sha256_bit_col152))
                    + (sha256_bit_col166))
                    - ((2)
                        * ((((sha256_bit_col147) * (sha256_bit_col152))
                            + ((sha256_bit_col152) * (sha256_bit_col166)))
                            + ((sha256_bit_col166) * (sha256_bit_col147)))))
                    + ((((4) * (sha256_bit_col147)) * (sha256_bit_col152))
                        * (sha256_bit_col166)))
                    * (32)))
                + ((((((sha256_bit_col148) + (sha256_bit_col153))
                    + (sha256_bit_col167))
                    - ((2)
                        * ((((sha256_bit_col148) * (sha256_bit_col153))
                            + ((sha256_bit_col153) * (sha256_bit_col167)))
                            + ((sha256_bit_col167) * (sha256_bit_col148)))))
                    + ((((4) * (sha256_bit_col148)) * (sha256_bit_col153))
                        * (sha256_bit_col167)))
                    * (64)))
                + ((((((sha256_bit_col149) + (sha256_bit_col154))
                    + (sha256_bit_col136))
                    - ((2)
                        * ((((sha256_bit_col149) * (sha256_bit_col154))
                            + ((sha256_bit_col154) * (sha256_bit_col136)))
                            + ((sha256_bit_col136) * (sha256_bit_col149)))))
                    + ((((4) * (sha256_bit_col149)) * (sha256_bit_col154))
                        * (sha256_bit_col136)))
                    * (128)))
                + ((((((sha256_bit_col150) + (sha256_bit_col155))
                    + (sha256_bit_col137))
                    - ((2)
                        * ((((sha256_bit_col150) * (sha256_bit_col155))
                            + ((sha256_bit_col155) * (sha256_bit_col137)))
                            + ((sha256_bit_col137) * (sha256_bit_col150)))))
                    + ((((4) * (sha256_bit_col150)) * (sha256_bit_col155))
                        * (sha256_bit_col137)))
                    * (256)))
                + ((((((sha256_bit_col151) + (sha256_bit_col156))
                    + (sha256_bit_col138))
                    - ((2)
                        * ((((sha256_bit_col151) * (sha256_bit_col156))
                            + ((sha256_bit_col156) * (sha256_bit_col138)))
                            + ((sha256_bit_col138) * (sha256_bit_col151)))))
                    + ((((4) * (sha256_bit_col151)) * (sha256_bit_col156))
                        * (sha256_bit_col138)))
                    * (512)))
                + ((((((sha256_bit_col152) + (sha256_bit_col157))
                    + (sha256_bit_col139))
                    - ((2)
                        * ((((sha256_bit_col152) * (sha256_bit_col157))
                            + ((sha256_bit_col157) * (sha256_bit_col139)))
                            + ((sha256_bit_col139) * (sha256_bit_col152)))))
                    + ((((4) * (sha256_bit_col152)) * (sha256_bit_col157))
                        * (sha256_bit_col139)))
                    * (1024)))
                + ((((((sha256_bit_col153) + (sha256_bit_col158))
                    + (sha256_bit_col140))
                    - ((2)
                        * ((((sha256_bit_col153) * (sha256_bit_col158))
                            + ((sha256_bit_col158) * (sha256_bit_col140)))
                            + ((sha256_bit_col140) * (sha256_bit_col153)))))
                    + ((((4) * (sha256_bit_col153)) * (sha256_bit_col158))
                        * (sha256_bit_col140)))
                    * (2048)))
                + ((((((sha256_bit_col154) + (sha256_bit_col159))
                    + (sha256_bit_col141))
                    - ((2)
                        * ((((sha256_bit_col154) * (sha256_bit_col159))
                            + ((sha256_bit_col159) * (sha256_bit_col141)))
                            + ((sha256_bit_col141) * (sha256_bit_col154)))))
                    + ((((4) * (sha256_bit_col154)) * (sha256_bit_col159))
                        * (sha256_bit_col141)))
                    * (4096)))
                + ((((((sha256_bit_col155) + (sha256_bit_col160)) + (sha256_bit_col142))
                    - ((2)
                        * ((((sha256_bit_col155) * (sha256_bit_col160))
                            + ((sha256_bit_col160) * (sha256_bit_col142)))
                            + ((sha256_bit_col142) * (sha256_bit_col155)))))
                    + ((((4) * (sha256_bit_col155)) * (sha256_bit_col160))
                        * (sha256_bit_col142)))
                    * (8192)))
                + ((((((sha256_bit_col156) + (sha256_bit_col161)) + (sha256_bit_col143))
                    - ((2)
                        * ((((sha256_bit_col156) * (sha256_bit_col161))
                            + ((sha256_bit_col161) * (sha256_bit_col143)))
                            + ((sha256_bit_col143) * (sha256_bit_col156)))))
                    + ((((4) * (sha256_bit_col156)) * (sha256_bit_col161))
                        * (sha256_bit_col143)))
                    * (16384)))
                + ((((((sha256_bit_col157) + (sha256_bit_col162)) + (sha256_bit_col144))
                    - ((2)
                        * ((((sha256_bit_col157) * (sha256_bit_col162))
                            + ((sha256_bit_col162) * (sha256_bit_col144)))
                            + ((sha256_bit_col144) * (sha256_bit_col157)))))
                    + ((((4) * (sha256_bit_col157)) * (sha256_bit_col162))
                        * (sha256_bit_col144)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col200)
                + ((sha256_bit_col136)
                    * ((sha256_bit_col168) - (sha256_bit_col200))))
                + (((sha256_bit_col201)
                    + ((sha256_bit_col137)
                        * ((sha256_bit_col169) - (sha256_bit_col201))))
                    * (2)))
                + (((sha256_bit_col202)
                    + ((sha256_bit_col138)
                        * ((sha256_bit_col170) - (sha256_bit_col202))))
                    * (4)))
                + (((sha256_bit_col203)
                    + ((sha256_bit_col139)
                        * ((sha256_bit_col171) - (sha256_bit_col203))))
                    * (8)))
                + (((sha256_bit_col204)
                    + ((sha256_bit_col140)
                        * ((sha256_bit_col172) - (sha256_bit_col204))))
                    * (16)))
                + (((sha256_bit_col205)
                    + ((sha256_bit_col141)
                        * ((sha256_bit_col173) - (sha256_bit_col205))))
                    * (32)))
                + (((sha256_bit_col206)
                    + ((sha256_bit_col142)
                        * ((sha256_bit_col174) - (sha256_bit_col206))))
                    * (64)))
                + (((sha256_bit_col207)
                    + ((sha256_bit_col143)
                        * ((sha256_bit_col175) - (sha256_bit_col207))))
                    * (128)))
                + (((sha256_bit_col208)
                    + ((sha256_bit_col144)
                        * ((sha256_bit_col176) - (sha256_bit_col208))))
                    * (256)))
                + (((sha256_bit_col209)
                    + ((sha256_bit_col145)
                        * ((sha256_bit_col177) - (sha256_bit_col209))))
                    * (512)))
                + (((sha256_bit_col210)
                    + ((sha256_bit_col146)
                        * ((sha256_bit_col178) - (sha256_bit_col210))))
                    * (1024)))
                + (((sha256_bit_col211)
                    + ((sha256_bit_col147)
                        * ((sha256_bit_col179) - (sha256_bit_col211))))
                    * (2048)))
                + (((sha256_bit_col212)
                    + ((sha256_bit_col148) * ((sha256_bit_col180) - (sha256_bit_col212))))
                    * (4096)))
                + (((sha256_bit_col213)
                    + ((sha256_bit_col149) * ((sha256_bit_col181) - (sha256_bit_col213))))
                    * (8192)))
                + (((sha256_bit_col214)
                    + ((sha256_bit_col150) * ((sha256_bit_col182) - (sha256_bit_col214))))
                    * (16384)))
                + (((sha256_bit_col215)
                    + ((sha256_bit_col151) * ((sha256_bit_col183) - (sha256_bit_col215))))
                    * (32768))))
            + (sha256_rounds_k_lo_0))
            + (input_w_0_limb_0_col16))
            - ((((((((((((((((sum_bit_col232) + ((sum_bit_col233) * (2)))
                + ((sum_bit_col234) * (4)))
                + ((sum_bit_col235) * (8)))
                + ((sum_bit_col236) * (16)))
                + ((sum_bit_col237) * (32)))
                + ((sum_bit_col238) * (64)))
                + ((sum_bit_col239) * (128)))
                + ((sum_bit_col240) * (256)))
                + ((sum_bit_col241) * (512)))
                + ((sum_bit_col242) * (1024)))
                + ((sum_bit_col243) * (2048)))
                + ((sum_bit_col244) * (4096)))
                + ((sum_bit_col245) * (8192)))
                + ((sum_bit_col246) * (16384)))
                + ((sum_bit_col247) * (32768))))
            - ((65536)
                * (((carry_lo_bit_col248) + ((carry_lo_bit_col249) * (2)))
                    + ((carry_lo_bit_col250) * (4))))
    );
    acc.add_constraint(context, constraint_223_value);

    // bit is 0 or 1.
    let constraint_224_value = eval!(context, (sum_bit_col251) * ((sum_bit_col251) - (1)));
    acc.add_constraint(context, constraint_224_value);

    // bit is 0 or 1.
    let constraint_225_value = eval!(context, (sum_bit_col252) * ((sum_bit_col252) - (1)));
    acc.add_constraint(context, constraint_225_value);

    // bit is 0 or 1.
    let constraint_226_value = eval!(context, (sum_bit_col253) * ((sum_bit_col253) - (1)));
    acc.add_constraint(context, constraint_226_value);

    // bit is 0 or 1.
    let constraint_227_value = eval!(context, (sum_bit_col254) * ((sum_bit_col254) - (1)));
    acc.add_constraint(context, constraint_227_value);

    // bit is 0 or 1.
    let constraint_228_value = eval!(context, (sum_bit_col255) * ((sum_bit_col255) - (1)));
    acc.add_constraint(context, constraint_228_value);

    // bit is 0 or 1.
    let constraint_229_value = eval!(context, (sum_bit_col256) * ((sum_bit_col256) - (1)));
    acc.add_constraint(context, constraint_229_value);

    // bit is 0 or 1.
    let constraint_230_value = eval!(context, (sum_bit_col257) * ((sum_bit_col257) - (1)));
    acc.add_constraint(context, constraint_230_value);

    // bit is 0 or 1.
    let constraint_231_value = eval!(context, (sum_bit_col258) * ((sum_bit_col258) - (1)));
    acc.add_constraint(context, constraint_231_value);

    // bit is 0 or 1.
    let constraint_232_value = eval!(context, (sum_bit_col259) * ((sum_bit_col259) - (1)));
    acc.add_constraint(context, constraint_232_value);

    // bit is 0 or 1.
    let constraint_233_value = eval!(context, (sum_bit_col260) * ((sum_bit_col260) - (1)));
    acc.add_constraint(context, constraint_233_value);

    // bit is 0 or 1.
    let constraint_234_value = eval!(context, (sum_bit_col261) * ((sum_bit_col261) - (1)));
    acc.add_constraint(context, constraint_234_value);

    // bit is 0 or 1.
    let constraint_235_value = eval!(context, (sum_bit_col262) * ((sum_bit_col262) - (1)));
    acc.add_constraint(context, constraint_235_value);

    // bit is 0 or 1.
    let constraint_236_value = eval!(context, (sum_bit_col263) * ((sum_bit_col263) - (1)));
    acc.add_constraint(context, constraint_236_value);

    // bit is 0 or 1.
    let constraint_237_value = eval!(context, (sum_bit_col264) * ((sum_bit_col264) - (1)));
    acc.add_constraint(context, constraint_237_value);

    // bit is 0 or 1.
    let constraint_238_value = eval!(context, (sum_bit_col265) * ((sum_bit_col265) - (1)));
    acc.add_constraint(context, constraint_238_value);

    // bit is 0 or 1.
    let constraint_239_value = eval!(context, (sum_bit_col266) * ((sum_bit_col266) - (1)));
    acc.add_constraint(context, constraint_239_value);

    // bit is 0 or 1.
    let constraint_240_value =
        eval!(context, (carry_hi_bit_col267) * ((carry_hi_bit_col267) - (1)));
    acc.add_constraint(context, constraint_240_value);

    // bit is 0 or 1.
    let constraint_241_value =
        eval!(context, (carry_hi_bit_col268) * ((carry_hi_bit_col268) - (1)));
    acc.add_constraint(context, constraint_241_value);

    // bit is 0 or 1.
    let constraint_242_value =
        eval!(context, (carry_hi_bit_col269) * ((carry_hi_bit_col269) - (1)));
    acc.add_constraint(context, constraint_242_value);

    // sum high equation.
    let constraint_243_value = eval!(
        context,
        ((((((((input_state_in_3_limb_1_col7) + (input_state_in_7_limb_1_col15))
            + ((((((((((((((((((((sha256_bit_col158) + (sha256_bit_col163))
                + (sha256_bit_col145))
                - ((2)
                    * ((((sha256_bit_col158) * (sha256_bit_col163))
                        + ((sha256_bit_col163) * (sha256_bit_col145)))
                        + ((sha256_bit_col145) * (sha256_bit_col158)))))
                + ((((4) * (sha256_bit_col158)) * (sha256_bit_col163))
                    * (sha256_bit_col145)))
                + ((((((sha256_bit_col159) + (sha256_bit_col164))
                    + (sha256_bit_col146))
                    - ((2)
                        * ((((sha256_bit_col159) * (sha256_bit_col164))
                            + ((sha256_bit_col164)
                                * (sha256_bit_col146)))
                            + ((sha256_bit_col146) * (sha256_bit_col159)))))
                    + ((((4) * (sha256_bit_col159)) * (sha256_bit_col164))
                        * (sha256_bit_col146)))
                    * (2)))
                + ((((((sha256_bit_col160) + (sha256_bit_col165))
                    + (sha256_bit_col147))
                    - ((2)
                        * ((((sha256_bit_col160) * (sha256_bit_col165))
                            + ((sha256_bit_col165) * (sha256_bit_col147)))
                            + ((sha256_bit_col147) * (sha256_bit_col160)))))
                    + ((((4) * (sha256_bit_col160)) * (sha256_bit_col165))
                        * (sha256_bit_col147)))
                    * (4)))
                + ((((((sha256_bit_col161) + (sha256_bit_col166))
                    + (sha256_bit_col148))
                    - ((2)
                        * ((((sha256_bit_col161) * (sha256_bit_col166))
                            + ((sha256_bit_col166) * (sha256_bit_col148)))
                            + ((sha256_bit_col148) * (sha256_bit_col161)))))
                    + ((((4) * (sha256_bit_col161)) * (sha256_bit_col166))
                        * (sha256_bit_col148)))
                    * (8)))
                + ((((((sha256_bit_col162) + (sha256_bit_col167))
                    + (sha256_bit_col149))
                    - ((2)
                        * ((((sha256_bit_col162) * (sha256_bit_col167))
                            + ((sha256_bit_col167) * (sha256_bit_col149)))
                            + ((sha256_bit_col149) * (sha256_bit_col162)))))
                    + ((((4) * (sha256_bit_col162)) * (sha256_bit_col167))
                        * (sha256_bit_col149)))
                    * (16)))
                + ((((((sha256_bit_col163) + (sha256_bit_col136))
                    + (sha256_bit_col150))
                    - ((2)
                        * ((((sha256_bit_col163) * (sha256_bit_col136))
                            + ((sha256_bit_col136) * (sha256_bit_col150)))
                            + ((sha256_bit_col150) * (sha256_bit_col163)))))
                    + ((((4) * (sha256_bit_col163)) * (sha256_bit_col136))
                        * (sha256_bit_col150)))
                    * (32)))
                + ((((((sha256_bit_col164) + (sha256_bit_col137))
                    + (sha256_bit_col151))
                    - ((2)
                        * ((((sha256_bit_col164) * (sha256_bit_col137))
                            + ((sha256_bit_col137) * (sha256_bit_col151)))
                            + ((sha256_bit_col151) * (sha256_bit_col164)))))
                    + ((((4) * (sha256_bit_col164)) * (sha256_bit_col137))
                        * (sha256_bit_col151)))
                    * (64)))
                + ((((((sha256_bit_col165) + (sha256_bit_col138))
                    + (sha256_bit_col152))
                    - ((2)
                        * ((((sha256_bit_col165) * (sha256_bit_col138))
                            + ((sha256_bit_col138) * (sha256_bit_col152)))
                            + ((sha256_bit_col152) * (sha256_bit_col165)))))
                    + ((((4) * (sha256_bit_col165)) * (sha256_bit_col138))
                        * (sha256_bit_col152)))
                    * (128)))
                + ((((((sha256_bit_col166) + (sha256_bit_col139))
                    + (sha256_bit_col153))
                    - ((2)
                        * ((((sha256_bit_col166) * (sha256_bit_col139))
                            + ((sha256_bit_col139) * (sha256_bit_col153)))
                            + ((sha256_bit_col153) * (sha256_bit_col166)))))
                    + ((((4) * (sha256_bit_col166)) * (sha256_bit_col139))
                        * (sha256_bit_col153)))
                    * (256)))
                + ((((((sha256_bit_col167) + (sha256_bit_col140))
                    + (sha256_bit_col154))
                    - ((2)
                        * ((((sha256_bit_col167) * (sha256_bit_col140))
                            + ((sha256_bit_col140) * (sha256_bit_col154)))
                            + ((sha256_bit_col154) * (sha256_bit_col167)))))
                    + ((((4) * (sha256_bit_col167)) * (sha256_bit_col140))
                        * (sha256_bit_col154)))
                    * (512)))
                + ((((((sha256_bit_col136) + (sha256_bit_col141))
                    + (sha256_bit_col155))
                    - ((2)
                        * ((((sha256_bit_col136) * (sha256_bit_col141))
                            + ((sha256_bit_col141) * (sha256_bit_col155)))
                            + ((sha256_bit_col155) * (sha256_bit_col136)))))
                    + ((((4) * (sha256_bit_col136)) * (sha256_bit_col141))
                        * (sha256_bit_col155)))
                    * (1024)))
                + ((((((sha256_bit_col137) + (sha256_bit_col142))
                    + (sha256_bit_col156))
                    - ((2)
                        * ((((sha256_bit_col137) * (sha256_bit_col142))
                            + ((sha256_bit_col142) * (sha256_bit_col156)))
                            + ((sha256_bit_col156) * (sha256_bit_col137)))))
                    + ((((4) * (sha256_bit_col137)) * (sha256_bit_col142))
                        * (sha256_bit_col156)))
                    * (2048)))
                + ((((((sha256_bit_col138) + (sha256_bit_col143))
                    + (sha256_bit_col157))
                    - ((2)
                        * ((((sha256_bit_col138) * (sha256_bit_col143))
                            + ((sha256_bit_col143) * (sha256_bit_col157)))
                            + ((sha256_bit_col157) * (sha256_bit_col138)))))
                    + ((((4) * (sha256_bit_col138)) * (sha256_bit_col143))
                        * (sha256_bit_col157)))
                    * (4096)))
                + ((((((sha256_bit_col139) + (sha256_bit_col144))
                    + (sha256_bit_col158))
                    - ((2)
                        * ((((sha256_bit_col139) * (sha256_bit_col144))
                            + ((sha256_bit_col144) * (sha256_bit_col158)))
                            + ((sha256_bit_col158) * (sha256_bit_col139)))))
                    + ((((4) * (sha256_bit_col139)) * (sha256_bit_col144))
                        * (sha256_bit_col158)))
                    * (8192)))
                + ((((((sha256_bit_col140) + (sha256_bit_col145)) + (sha256_bit_col159))
                    - ((2)
                        * ((((sha256_bit_col140) * (sha256_bit_col145))
                            + ((sha256_bit_col145) * (sha256_bit_col159)))
                            + ((sha256_bit_col159) * (sha256_bit_col140)))))
                    + ((((4) * (sha256_bit_col140)) * (sha256_bit_col145))
                        * (sha256_bit_col159)))
                    * (16384)))
                + ((((((sha256_bit_col141) + (sha256_bit_col146)) + (sha256_bit_col160))
                    - ((2)
                        * ((((sha256_bit_col141) * (sha256_bit_col146))
                            + ((sha256_bit_col146) * (sha256_bit_col160)))
                            + ((sha256_bit_col160) * (sha256_bit_col141)))))
                    + ((((4) * (sha256_bit_col141)) * (sha256_bit_col146))
                        * (sha256_bit_col160)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col216)
                + ((sha256_bit_col152)
                    * ((sha256_bit_col184) - (sha256_bit_col216))))
                + (((sha256_bit_col217)
                    + ((sha256_bit_col153)
                        * ((sha256_bit_col185) - (sha256_bit_col217))))
                    * (2)))
                + (((sha256_bit_col218)
                    + ((sha256_bit_col154)
                        * ((sha256_bit_col186) - (sha256_bit_col218))))
                    * (4)))
                + (((sha256_bit_col219)
                    + ((sha256_bit_col155)
                        * ((sha256_bit_col187) - (sha256_bit_col219))))
                    * (8)))
                + (((sha256_bit_col220)
                    + ((sha256_bit_col156)
                        * ((sha256_bit_col188) - (sha256_bit_col220))))
                    * (16)))
                + (((sha256_bit_col221)
                    + ((sha256_bit_col157)
                        * ((sha256_bit_col189) - (sha256_bit_col221))))
                    * (32)))
                + (((sha256_bit_col222)
                    + ((sha256_bit_col158)
                        * ((sha256_bit_col190) - (sha256_bit_col222))))
                    * (64)))
                + (((sha256_bit_col223)
                    + ((sha256_bit_col159)
                        * ((sha256_bit_col191) - (sha256_bit_col223))))
                    * (128)))
                + (((sha256_bit_col224)
                    + ((sha256_bit_col160)
                        * ((sha256_bit_col192) - (sha256_bit_col224))))
                    * (256)))
                + (((sha256_bit_col225)
                    + ((sha256_bit_col161)
                        * ((sha256_bit_col193) - (sha256_bit_col225))))
                    * (512)))
                + (((sha256_bit_col226)
                    + ((sha256_bit_col162)
                        * ((sha256_bit_col194) - (sha256_bit_col226))))
                    * (1024)))
                + (((sha256_bit_col227)
                    + ((sha256_bit_col163)
                        * ((sha256_bit_col195) - (sha256_bit_col227))))
                    * (2048)))
                + (((sha256_bit_col228)
                    + ((sha256_bit_col164)
                        * ((sha256_bit_col196) - (sha256_bit_col228))))
                    * (4096)))
                + (((sha256_bit_col229)
                    + ((sha256_bit_col165) * ((sha256_bit_col197) - (sha256_bit_col229))))
                    * (8192)))
                + (((sha256_bit_col230)
                    + ((sha256_bit_col166) * ((sha256_bit_col198) - (sha256_bit_col230))))
                    * (16384)))
                + (((sha256_bit_col231)
                    + ((sha256_bit_col167) * ((sha256_bit_col199) - (sha256_bit_col231))))
                    * (32768))))
            + (sha256_rounds_k_hi_0))
            + (input_w_0_limb_1_col17))
            + (((carry_lo_bit_col248) + ((carry_lo_bit_col249) * (2)))
                + ((carry_lo_bit_col250) * (4))))
            - ((((((((((((((((sum_bit_col251) + ((sum_bit_col252) * (2)))
                + ((sum_bit_col253) * (4)))
                + ((sum_bit_col254) * (8)))
                + ((sum_bit_col255) * (16)))
                + ((sum_bit_col256) * (32)))
                + ((sum_bit_col257) * (64)))
                + ((sum_bit_col258) * (128)))
                + ((sum_bit_col259) * (256)))
                + ((sum_bit_col260) * (512)))
                + ((sum_bit_col261) * (1024)))
                + ((sum_bit_col262) * (2048)))
                + ((sum_bit_col263) * (4096)))
                + ((sum_bit_col264) * (8192)))
                + ((sum_bit_col265) * (16384)))
                + ((sum_bit_col266) * (32768))))
            - ((65536)
                * (((carry_hi_bit_col267) + ((carry_hi_bit_col268) * (2)))
                    + ((carry_hi_bit_col269) * (4))))
    );
    acc.add_constraint(context, constraint_243_value);

    // bit is 0 or 1.
    let constraint_244_value = eval!(context, (sum_bit_col270) * ((sum_bit_col270) - (1)));
    acc.add_constraint(context, constraint_244_value);

    // bit is 0 or 1.
    let constraint_245_value = eval!(context, (sum_bit_col271) * ((sum_bit_col271) - (1)));
    acc.add_constraint(context, constraint_245_value);

    // bit is 0 or 1.
    let constraint_246_value = eval!(context, (sum_bit_col272) * ((sum_bit_col272) - (1)));
    acc.add_constraint(context, constraint_246_value);

    // bit is 0 or 1.
    let constraint_247_value = eval!(context, (sum_bit_col273) * ((sum_bit_col273) - (1)));
    acc.add_constraint(context, constraint_247_value);

    // bit is 0 or 1.
    let constraint_248_value = eval!(context, (sum_bit_col274) * ((sum_bit_col274) - (1)));
    acc.add_constraint(context, constraint_248_value);

    // bit is 0 or 1.
    let constraint_249_value = eval!(context, (sum_bit_col275) * ((sum_bit_col275) - (1)));
    acc.add_constraint(context, constraint_249_value);

    // bit is 0 or 1.
    let constraint_250_value = eval!(context, (sum_bit_col276) * ((sum_bit_col276) - (1)));
    acc.add_constraint(context, constraint_250_value);

    // bit is 0 or 1.
    let constraint_251_value = eval!(context, (sum_bit_col277) * ((sum_bit_col277) - (1)));
    acc.add_constraint(context, constraint_251_value);

    // bit is 0 or 1.
    let constraint_252_value = eval!(context, (sum_bit_col278) * ((sum_bit_col278) - (1)));
    acc.add_constraint(context, constraint_252_value);

    // bit is 0 or 1.
    let constraint_253_value = eval!(context, (sum_bit_col279) * ((sum_bit_col279) - (1)));
    acc.add_constraint(context, constraint_253_value);

    // bit is 0 or 1.
    let constraint_254_value = eval!(context, (sum_bit_col280) * ((sum_bit_col280) - (1)));
    acc.add_constraint(context, constraint_254_value);

    // bit is 0 or 1.
    let constraint_255_value = eval!(context, (sum_bit_col281) * ((sum_bit_col281) - (1)));
    acc.add_constraint(context, constraint_255_value);

    // bit is 0 or 1.
    let constraint_256_value = eval!(context, (sum_bit_col282) * ((sum_bit_col282) - (1)));
    acc.add_constraint(context, constraint_256_value);

    // bit is 0 or 1.
    let constraint_257_value = eval!(context, (sum_bit_col283) * ((sum_bit_col283) - (1)));
    acc.add_constraint(context, constraint_257_value);

    // bit is 0 or 1.
    let constraint_258_value = eval!(context, (sum_bit_col284) * ((sum_bit_col284) - (1)));
    acc.add_constraint(context, constraint_258_value);

    // bit is 0 or 1.
    let constraint_259_value = eval!(context, (sum_bit_col285) * ((sum_bit_col285) - (1)));
    acc.add_constraint(context, constraint_259_value);

    // bit is 0 or 1.
    let constraint_260_value =
        eval!(context, (carry_lo_bit_col286) * ((carry_lo_bit_col286) - (1)));
    acc.add_constraint(context, constraint_260_value);

    // bit is 0 or 1.
    let constraint_261_value =
        eval!(context, (carry_lo_bit_col287) * ((carry_lo_bit_col287) - (1)));
    acc.add_constraint(context, constraint_261_value);

    // bit is 0 or 1.
    let constraint_262_value =
        eval!(context, (carry_lo_bit_col288) * ((carry_lo_bit_col288) - (1)));
    acc.add_constraint(context, constraint_262_value);

    // sum low equation.
    let constraint_263_value = eval!(
        context,
        ((((((((input_state_in_7_limb_0_col14)
            + ((((((((((((((((((((sha256_bit_col142)
                + (sha256_bit_col147))
                + (sha256_bit_col161))
                - ((2)
                    * ((((sha256_bit_col142) * (sha256_bit_col147))
                        + ((sha256_bit_col147) * (sha256_bit_col161)))
                        + ((sha256_bit_col161) * (sha256_bit_col142)))))
                + ((((4) * (sha256_bit_col142)) * (sha256_bit_col147))
                    * (sha256_bit_col161)))
                + ((((((sha256_bit_col143) + (sha256_bit_col148))
                    + (sha256_bit_col162))
                    - ((2)
                        * ((((sha256_bit_col143) * (sha256_bit_col148))
                            + ((sha256_bit_col148)
                                * (sha256_bit_col162)))
                            + ((sha256_bit_col162)
                                * (sha256_bit_col143)))))
                    + ((((4) * (sha256_bit_col143)) * (sha256_bit_col148))
                        * (sha256_bit_col162)))
                    * (2)))
                + ((((((sha256_bit_col144) + (sha256_bit_col149))
                    + (sha256_bit_col163))
                    - ((2)
                        * ((((sha256_bit_col144) * (sha256_bit_col149))
                            + ((sha256_bit_col149)
                                * (sha256_bit_col163)))
                            + ((sha256_bit_col163) * (sha256_bit_col144)))))
                    + ((((4) * (sha256_bit_col144)) * (sha256_bit_col149))
                        * (sha256_bit_col163)))
                    * (4)))
                + ((((((sha256_bit_col145) + (sha256_bit_col150))
                    + (sha256_bit_col164))
                    - ((2)
                        * ((((sha256_bit_col145) * (sha256_bit_col150))
                            + ((sha256_bit_col150) * (sha256_bit_col164)))
                            + ((sha256_bit_col164) * (sha256_bit_col145)))))
                    + ((((4) * (sha256_bit_col145)) * (sha256_bit_col150))
                        * (sha256_bit_col164)))
                    * (8)))
                + ((((((sha256_bit_col146) + (sha256_bit_col151))
                    + (sha256_bit_col165))
                    - ((2)
                        * ((((sha256_bit_col146) * (sha256_bit_col151))
                            + ((sha256_bit_col151) * (sha256_bit_col165)))
                            + ((sha256_bit_col165) * (sha256_bit_col146)))))
                    + ((((4) * (sha256_bit_col146)) * (sha256_bit_col151))
                        * (sha256_bit_col165)))
                    * (16)))
                + ((((((sha256_bit_col147) + (sha256_bit_col152))
                    + (sha256_bit_col166))
                    - ((2)
                        * ((((sha256_bit_col147) * (sha256_bit_col152))
                            + ((sha256_bit_col152) * (sha256_bit_col166)))
                            + ((sha256_bit_col166) * (sha256_bit_col147)))))
                    + ((((4) * (sha256_bit_col147)) * (sha256_bit_col152))
                        * (sha256_bit_col166)))
                    * (32)))
                + ((((((sha256_bit_col148) + (sha256_bit_col153))
                    + (sha256_bit_col167))
                    - ((2)
                        * ((((sha256_bit_col148) * (sha256_bit_col153))
                            + ((sha256_bit_col153) * (sha256_bit_col167)))
                            + ((sha256_bit_col167) * (sha256_bit_col148)))))
                    + ((((4) * (sha256_bit_col148)) * (sha256_bit_col153))
                        * (sha256_bit_col167)))
                    * (64)))
                + ((((((sha256_bit_col149) + (sha256_bit_col154))
                    + (sha256_bit_col136))
                    - ((2)
                        * ((((sha256_bit_col149) * (sha256_bit_col154))
                            + ((sha256_bit_col154) * (sha256_bit_col136)))
                            + ((sha256_bit_col136) * (sha256_bit_col149)))))
                    + ((((4) * (sha256_bit_col149)) * (sha256_bit_col154))
                        * (sha256_bit_col136)))
                    * (128)))
                + ((((((sha256_bit_col150) + (sha256_bit_col155))
                    + (sha256_bit_col137))
                    - ((2)
                        * ((((sha256_bit_col150) * (sha256_bit_col155))
                            + ((sha256_bit_col155) * (sha256_bit_col137)))
                            + ((sha256_bit_col137) * (sha256_bit_col150)))))
                    + ((((4) * (sha256_bit_col150)) * (sha256_bit_col155))
                        * (sha256_bit_col137)))
                    * (256)))
                + ((((((sha256_bit_col151) + (sha256_bit_col156))
                    + (sha256_bit_col138))
                    - ((2)
                        * ((((sha256_bit_col151) * (sha256_bit_col156))
                            + ((sha256_bit_col156) * (sha256_bit_col138)))
                            + ((sha256_bit_col138) * (sha256_bit_col151)))))
                    + ((((4) * (sha256_bit_col151)) * (sha256_bit_col156))
                        * (sha256_bit_col138)))
                    * (512)))
                + ((((((sha256_bit_col152) + (sha256_bit_col157))
                    + (sha256_bit_col139))
                    - ((2)
                        * ((((sha256_bit_col152) * (sha256_bit_col157))
                            + ((sha256_bit_col157) * (sha256_bit_col139)))
                            + ((sha256_bit_col139) * (sha256_bit_col152)))))
                    + ((((4) * (sha256_bit_col152)) * (sha256_bit_col157))
                        * (sha256_bit_col139)))
                    * (1024)))
                + ((((((sha256_bit_col153) + (sha256_bit_col158))
                    + (sha256_bit_col140))
                    - ((2)
                        * ((((sha256_bit_col153) * (sha256_bit_col158))
                            + ((sha256_bit_col158) * (sha256_bit_col140)))
                            + ((sha256_bit_col140) * (sha256_bit_col153)))))
                    + ((((4) * (sha256_bit_col153)) * (sha256_bit_col158))
                        * (sha256_bit_col140)))
                    * (2048)))
                + ((((((sha256_bit_col154) + (sha256_bit_col159))
                    + (sha256_bit_col141))
                    - ((2)
                        * ((((sha256_bit_col154) * (sha256_bit_col159))
                            + ((sha256_bit_col159) * (sha256_bit_col141)))
                            + ((sha256_bit_col141) * (sha256_bit_col154)))))
                    + ((((4) * (sha256_bit_col154)) * (sha256_bit_col159))
                        * (sha256_bit_col141)))
                    * (4096)))
                + ((((((sha256_bit_col155) + (sha256_bit_col160))
                    + (sha256_bit_col142))
                    - ((2)
                        * ((((sha256_bit_col155) * (sha256_bit_col160))
                            + ((sha256_bit_col160) * (sha256_bit_col142)))
                            + ((sha256_bit_col142) * (sha256_bit_col155)))))
                    + ((((4) * (sha256_bit_col155)) * (sha256_bit_col160))
                        * (sha256_bit_col142)))
                    * (8192)))
                + ((((((sha256_bit_col156) + (sha256_bit_col161))
                    + (sha256_bit_col143))
                    - ((2)
                        * ((((sha256_bit_col156) * (sha256_bit_col161))
                            + ((sha256_bit_col161) * (sha256_bit_col143)))
                            + ((sha256_bit_col143) * (sha256_bit_col156)))))
                    + ((((4) * (sha256_bit_col156)) * (sha256_bit_col161))
                        * (sha256_bit_col143)))
                    * (16384)))
                + ((((((sha256_bit_col157) + (sha256_bit_col162)) + (sha256_bit_col144))
                    - ((2)
                        * ((((sha256_bit_col157) * (sha256_bit_col162))
                            + ((sha256_bit_col162) * (sha256_bit_col144)))
                            + ((sha256_bit_col144) * (sha256_bit_col157)))))
                    + ((((4) * (sha256_bit_col157)) * (sha256_bit_col162))
                        * (sha256_bit_col144)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col200)
                + ((sha256_bit_col136)
                    * ((sha256_bit_col168) - (sha256_bit_col200))))
                + (((sha256_bit_col201)
                    + ((sha256_bit_col137)
                        * ((sha256_bit_col169) - (sha256_bit_col201))))
                    * (2)))
                + (((sha256_bit_col202)
                    + ((sha256_bit_col138)
                        * ((sha256_bit_col170) - (sha256_bit_col202))))
                    * (4)))
                + (((sha256_bit_col203)
                    + ((sha256_bit_col139)
                        * ((sha256_bit_col171) - (sha256_bit_col203))))
                    * (8)))
                + (((sha256_bit_col204)
                    + ((sha256_bit_col140)
                        * ((sha256_bit_col172) - (sha256_bit_col204))))
                    * (16)))
                + (((sha256_bit_col205)
                    + ((sha256_bit_col141)
                        * ((sha256_bit_col173) - (sha256_bit_col205))))
                    * (32)))
                + (((sha256_bit_col206)
                    + ((sha256_bit_col142)
                        * ((sha256_bit_col174) - (sha256_bit_col206))))
                    * (64)))
                + (((sha256_bit_col207)
                    + ((sha256_bit_col143)
                        * ((sha256_bit_col175) - (sha256_bit_col207))))
                    * (128)))
                + (((sha256_bit_col208)
                    + ((sha256_bit_col144)
                        * ((sha256_bit_col176) - (sha256_bit_col208))))
                    * (256)))
                + (((sha256_bit_col209)
                    + ((sha256_bit_col145)
                        * ((sha256_bit_col177) - (sha256_bit_col209))))
                    * (512)))
                + (((sha256_bit_col210)
                    + ((sha256_bit_col146)
                        * ((sha256_bit_col178) - (sha256_bit_col210))))
                    * (1024)))
                + (((sha256_bit_col211)
                    + ((sha256_bit_col147)
                        * ((sha256_bit_col179) - (sha256_bit_col211))))
                    * (2048)))
                + (((sha256_bit_col212)
                    + ((sha256_bit_col148)
                        * ((sha256_bit_col180) - (sha256_bit_col212))))
                    * (4096)))
                + (((sha256_bit_col213)
                    + ((sha256_bit_col149)
                        * ((sha256_bit_col181) - (sha256_bit_col213))))
                    * (8192)))
                + (((sha256_bit_col214)
                    + ((sha256_bit_col150) * ((sha256_bit_col182) - (sha256_bit_col214))))
                    * (16384)))
                + (((sha256_bit_col215)
                    + ((sha256_bit_col151) * ((sha256_bit_col183) - (sha256_bit_col215))))
                    * (32768))))
            + (sha256_rounds_k_lo_0))
            + (input_w_0_limb_0_col16))
            + ((((((((((((((((((((sha256_bit_col42) + (sha256_bit_col53))
                + (sha256_bit_col62))
                - ((2)
                    * ((((sha256_bit_col42) * (sha256_bit_col53))
                        + ((sha256_bit_col53) * (sha256_bit_col62)))
                        + ((sha256_bit_col62) * (sha256_bit_col42)))))
                + ((((4) * (sha256_bit_col42)) * (sha256_bit_col53))
                    * (sha256_bit_col62)))
                + ((((((sha256_bit_col43) + (sha256_bit_col54))
                    + (sha256_bit_col63))
                    - ((2)
                        * ((((sha256_bit_col43) * (sha256_bit_col54))
                            + ((sha256_bit_col54) * (sha256_bit_col63)))
                            + ((sha256_bit_col63) * (sha256_bit_col43)))))
                    + ((((4) * (sha256_bit_col43)) * (sha256_bit_col54))
                        * (sha256_bit_col63)))
                    * (2)))
                + ((((((sha256_bit_col44) + (sha256_bit_col55))
                    + (sha256_bit_col64))
                    - ((2)
                        * ((((sha256_bit_col44) * (sha256_bit_col55))
                            + ((sha256_bit_col55) * (sha256_bit_col64)))
                            + ((sha256_bit_col64) * (sha256_bit_col44)))))
                    + ((((4) * (sha256_bit_col44)) * (sha256_bit_col55))
                        * (sha256_bit_col64)))
                    * (4)))
                + ((((((sha256_bit_col45) + (sha256_bit_col56))
                    + (sha256_bit_col65))
                    - ((2)
                        * ((((sha256_bit_col45) * (sha256_bit_col56))
                            + ((sha256_bit_col56) * (sha256_bit_col65)))
                            + ((sha256_bit_col65) * (sha256_bit_col45)))))
                    + ((((4) * (sha256_bit_col45)) * (sha256_bit_col56))
                        * (sha256_bit_col65)))
                    * (8)))
                + ((((((sha256_bit_col46) + (sha256_bit_col57))
                    + (sha256_bit_col66))
                    - ((2)
                        * ((((sha256_bit_col46) * (sha256_bit_col57))
                            + ((sha256_bit_col57) * (sha256_bit_col66)))
                            + ((sha256_bit_col66) * (sha256_bit_col46)))))
                    + ((((4) * (sha256_bit_col46)) * (sha256_bit_col57))
                        * (sha256_bit_col66)))
                    * (16)))
                + ((((((sha256_bit_col47) + (sha256_bit_col58))
                    + (sha256_bit_col67))
                    - ((2)
                        * ((((sha256_bit_col47) * (sha256_bit_col58))
                            + ((sha256_bit_col58) * (sha256_bit_col67)))
                            + ((sha256_bit_col67) * (sha256_bit_col47)))))
                    + ((((4) * (sha256_bit_col47)) * (sha256_bit_col58))
                        * (sha256_bit_col67)))
                    * (32)))
                + ((((((sha256_bit_col48) + (sha256_bit_col59))
                    + (sha256_bit_col68))
                    - ((2)
                        * ((((sha256_bit_col48) * (sha256_bit_col59))
                            + ((sha256_bit_col59) * (sha256_bit_col68)))
                            + ((sha256_bit_col68) * (sha256_bit_col48)))))
                    + ((((4) * (sha256_bit_col48)) * (sha256_bit_col59))
                        * (sha256_bit_col68)))
                    * (64)))
                + ((((((sha256_bit_col49) + (sha256_bit_col60))
                    + (sha256_bit_col69))
                    - ((2)
                        * ((((sha256_bit_col49) * (sha256_bit_col60))
                            + ((sha256_bit_col60) * (sha256_bit_col69)))
                            + ((sha256_bit_col69) * (sha256_bit_col49)))))
                    + ((((4) * (sha256_bit_col49)) * (sha256_bit_col60))
                        * (sha256_bit_col69)))
                    * (128)))
                + ((((((sha256_bit_col50) + (sha256_bit_col61)) + (sha256_bit_col70))
                    - ((2)
                        * ((((sha256_bit_col50) * (sha256_bit_col61))
                            + ((sha256_bit_col61) * (sha256_bit_col70)))
                            + ((sha256_bit_col70) * (sha256_bit_col50)))))
                    + ((((4) * (sha256_bit_col50)) * (sha256_bit_col61))
                        * (sha256_bit_col70)))
                    * (256)))
                + ((((((sha256_bit_col51) + (sha256_bit_col62)) + (sha256_bit_col71))
                    - ((2)
                        * ((((sha256_bit_col51) * (sha256_bit_col62))
                            + ((sha256_bit_col62) * (sha256_bit_col71)))
                            + ((sha256_bit_col71) * (sha256_bit_col51)))))
                    + ((((4) * (sha256_bit_col51)) * (sha256_bit_col62))
                        * (sha256_bit_col71)))
                    * (512)))
                + ((((((sha256_bit_col52) + (sha256_bit_col63)) + (sha256_bit_col40))
                    - ((2)
                        * ((((sha256_bit_col52) * (sha256_bit_col63))
                            + ((sha256_bit_col63) * (sha256_bit_col40)))
                            + ((sha256_bit_col40) * (sha256_bit_col52)))))
                    + ((((4) * (sha256_bit_col52)) * (sha256_bit_col63))
                        * (sha256_bit_col40)))
                    * (1024)))
                + ((((((sha256_bit_col53) + (sha256_bit_col64)) + (sha256_bit_col41))
                    - ((2)
                        * ((((sha256_bit_col53) * (sha256_bit_col64))
                            + ((sha256_bit_col64) * (sha256_bit_col41)))
                            + ((sha256_bit_col41) * (sha256_bit_col53)))))
                    + ((((4) * (sha256_bit_col53)) * (sha256_bit_col64))
                        * (sha256_bit_col41)))
                    * (2048)))
                + ((((((sha256_bit_col54) + (sha256_bit_col65)) + (sha256_bit_col42))
                    - ((2)
                        * ((((sha256_bit_col54) * (sha256_bit_col65))
                            + ((sha256_bit_col65) * (sha256_bit_col42)))
                            + ((sha256_bit_col42) * (sha256_bit_col54)))))
                    + ((((4) * (sha256_bit_col54)) * (sha256_bit_col65))
                        * (sha256_bit_col42)))
                    * (4096)))
                + ((((((sha256_bit_col55) + (sha256_bit_col66)) + (sha256_bit_col43))
                    - ((2)
                        * ((((sha256_bit_col55) * (sha256_bit_col66))
                            + ((sha256_bit_col66) * (sha256_bit_col43)))
                            + ((sha256_bit_col43) * (sha256_bit_col55)))))
                    + ((((4) * (sha256_bit_col55)) * (sha256_bit_col66))
                        * (sha256_bit_col43)))
                    * (8192)))
                + ((((((sha256_bit_col56) + (sha256_bit_col67)) + (sha256_bit_col44))
                    - ((2)
                        * ((((sha256_bit_col56) * (sha256_bit_col67))
                            + ((sha256_bit_col67) * (sha256_bit_col44)))
                            + ((sha256_bit_col44) * (sha256_bit_col56)))))
                    + ((((4) * (sha256_bit_col56)) * (sha256_bit_col67))
                        * (sha256_bit_col44)))
                    * (16384)))
                + ((((((sha256_bit_col57) + (sha256_bit_col68)) + (sha256_bit_col45))
                    - ((2)
                        * ((((sha256_bit_col57) * (sha256_bit_col68))
                            + ((sha256_bit_col68) * (sha256_bit_col45)))
                            + ((sha256_bit_col45) * (sha256_bit_col57)))))
                    + ((((4) * (sha256_bit_col57)) * (sha256_bit_col68))
                        * (sha256_bit_col45)))
                    * (32768))))
            + ((((((((((((((((((((sha256_bit_col40) * (sha256_bit_col72))
                + ((sha256_bit_col72) * (sha256_bit_col104)))
                + ((sha256_bit_col104) * (sha256_bit_col40)))
                - ((((2) * (sha256_bit_col40)) * (sha256_bit_col72))
                    * (sha256_bit_col104)))
                + ((((((sha256_bit_col41) * (sha256_bit_col73))
                    + ((sha256_bit_col73) * (sha256_bit_col105)))
                    + ((sha256_bit_col105) * (sha256_bit_col41)))
                    - ((((2) * (sha256_bit_col41)) * (sha256_bit_col73))
                        * (sha256_bit_col105)))
                    * (2)))
                + ((((((sha256_bit_col42) * (sha256_bit_col74))
                    + ((sha256_bit_col74) * (sha256_bit_col106)))
                    + ((sha256_bit_col106) * (sha256_bit_col42)))
                    - ((((2) * (sha256_bit_col42)) * (sha256_bit_col74))
                        * (sha256_bit_col106)))
                    * (4)))
                + ((((((sha256_bit_col43) * (sha256_bit_col75))
                    + ((sha256_bit_col75) * (sha256_bit_col107)))
                    + ((sha256_bit_col107) * (sha256_bit_col43)))
                    - ((((2) * (sha256_bit_col43)) * (sha256_bit_col75))
                        * (sha256_bit_col107)))
                    * (8)))
                + ((((((sha256_bit_col44) * (sha256_bit_col76))
                    + ((sha256_bit_col76) * (sha256_bit_col108)))
                    + ((sha256_bit_col108) * (sha256_bit_col44)))
                    - ((((2) * (sha256_bit_col44)) * (sha256_bit_col76))
                        * (sha256_bit_col108)))
                    * (16)))
                + ((((((sha256_bit_col45) * (sha256_bit_col77))
                    + ((sha256_bit_col77) * (sha256_bit_col109)))
                    + ((sha256_bit_col109) * (sha256_bit_col45)))
                    - ((((2) * (sha256_bit_col45)) * (sha256_bit_col77))
                        * (sha256_bit_col109)))
                    * (32)))
                + ((((((sha256_bit_col46) * (sha256_bit_col78))
                    + ((sha256_bit_col78) * (sha256_bit_col110)))
                    + ((sha256_bit_col110) * (sha256_bit_col46)))
                    - ((((2) * (sha256_bit_col46)) * (sha256_bit_col78))
                        * (sha256_bit_col110)))
                    * (64)))
                + ((((((sha256_bit_col47) * (sha256_bit_col79))
                    + ((sha256_bit_col79) * (sha256_bit_col111)))
                    + ((sha256_bit_col111) * (sha256_bit_col47)))
                    - ((((2) * (sha256_bit_col47)) * (sha256_bit_col79))
                        * (sha256_bit_col111)))
                    * (128)))
                + ((((((sha256_bit_col48) * (sha256_bit_col80))
                    + ((sha256_bit_col80) * (sha256_bit_col112)))
                    + ((sha256_bit_col112) * (sha256_bit_col48)))
                    - ((((2) * (sha256_bit_col48)) * (sha256_bit_col80))
                        * (sha256_bit_col112)))
                    * (256)))
                + ((((((sha256_bit_col49) * (sha256_bit_col81))
                    + ((sha256_bit_col81) * (sha256_bit_col113)))
                    + ((sha256_bit_col113) * (sha256_bit_col49)))
                    - ((((2) * (sha256_bit_col49)) * (sha256_bit_col81))
                        * (sha256_bit_col113)))
                    * (512)))
                + ((((((sha256_bit_col50) * (sha256_bit_col82))
                    + ((sha256_bit_col82) * (sha256_bit_col114)))
                    + ((sha256_bit_col114) * (sha256_bit_col50)))
                    - ((((2) * (sha256_bit_col50)) * (sha256_bit_col82))
                        * (sha256_bit_col114)))
                    * (1024)))
                + ((((((sha256_bit_col51) * (sha256_bit_col83))
                    + ((sha256_bit_col83) * (sha256_bit_col115)))
                    + ((sha256_bit_col115) * (sha256_bit_col51)))
                    - ((((2) * (sha256_bit_col51)) * (sha256_bit_col83))
                        * (sha256_bit_col115)))
                    * (2048)))
                + ((((((sha256_bit_col52) * (sha256_bit_col84))
                    + ((sha256_bit_col84) * (sha256_bit_col116)))
                    + ((sha256_bit_col116) * (sha256_bit_col52)))
                    - ((((2) * (sha256_bit_col52)) * (sha256_bit_col84))
                        * (sha256_bit_col116)))
                    * (4096)))
                + ((((((sha256_bit_col53) * (sha256_bit_col85))
                    + ((sha256_bit_col85) * (sha256_bit_col117)))
                    + ((sha256_bit_col117) * (sha256_bit_col53)))
                    - ((((2) * (sha256_bit_col53)) * (sha256_bit_col85))
                        * (sha256_bit_col117)))
                    * (8192)))
                + ((((((sha256_bit_col54) * (sha256_bit_col86))
                    + ((sha256_bit_col86) * (sha256_bit_col118)))
                    + ((sha256_bit_col118) * (sha256_bit_col54)))
                    - ((((2) * (sha256_bit_col54)) * (sha256_bit_col86))
                        * (sha256_bit_col118)))
                    * (16384)))
                + ((((((sha256_bit_col55) * (sha256_bit_col87))
                    + ((sha256_bit_col87) * (sha256_bit_col119)))
                    + ((sha256_bit_col119) * (sha256_bit_col55)))
                    - ((((2) * (sha256_bit_col55)) * (sha256_bit_col87))
                        * (sha256_bit_col119)))
                    * (32768))))
            - ((((((((((((((((sum_bit_col270) + ((sum_bit_col271) * (2)))
                + ((sum_bit_col272) * (4)))
                + ((sum_bit_col273) * (8)))
                + ((sum_bit_col274) * (16)))
                + ((sum_bit_col275) * (32)))
                + ((sum_bit_col276) * (64)))
                + ((sum_bit_col277) * (128)))
                + ((sum_bit_col278) * (256)))
                + ((sum_bit_col279) * (512)))
                + ((sum_bit_col280) * (1024)))
                + ((sum_bit_col281) * (2048)))
                + ((sum_bit_col282) * (4096)))
                + ((sum_bit_col283) * (8192)))
                + ((sum_bit_col284) * (16384)))
                + ((sum_bit_col285) * (32768))))
            - ((65536)
                * (((carry_lo_bit_col286) + ((carry_lo_bit_col287) * (2)))
                    + ((carry_lo_bit_col288) * (4))))
    );
    acc.add_constraint(context, constraint_263_value);

    // bit is 0 or 1.
    let constraint_264_value = eval!(context, (sum_bit_col289) * ((sum_bit_col289) - (1)));
    acc.add_constraint(context, constraint_264_value);

    // bit is 0 or 1.
    let constraint_265_value = eval!(context, (sum_bit_col290) * ((sum_bit_col290) - (1)));
    acc.add_constraint(context, constraint_265_value);

    // bit is 0 or 1.
    let constraint_266_value = eval!(context, (sum_bit_col291) * ((sum_bit_col291) - (1)));
    acc.add_constraint(context, constraint_266_value);

    // bit is 0 or 1.
    let constraint_267_value = eval!(context, (sum_bit_col292) * ((sum_bit_col292) - (1)));
    acc.add_constraint(context, constraint_267_value);

    // bit is 0 or 1.
    let constraint_268_value = eval!(context, (sum_bit_col293) * ((sum_bit_col293) - (1)));
    acc.add_constraint(context, constraint_268_value);

    // bit is 0 or 1.
    let constraint_269_value = eval!(context, (sum_bit_col294) * ((sum_bit_col294) - (1)));
    acc.add_constraint(context, constraint_269_value);

    // bit is 0 or 1.
    let constraint_270_value = eval!(context, (sum_bit_col295) * ((sum_bit_col295) - (1)));
    acc.add_constraint(context, constraint_270_value);

    // bit is 0 or 1.
    let constraint_271_value = eval!(context, (sum_bit_col296) * ((sum_bit_col296) - (1)));
    acc.add_constraint(context, constraint_271_value);

    // bit is 0 or 1.
    let constraint_272_value = eval!(context, (sum_bit_col297) * ((sum_bit_col297) - (1)));
    acc.add_constraint(context, constraint_272_value);

    // bit is 0 or 1.
    let constraint_273_value = eval!(context, (sum_bit_col298) * ((sum_bit_col298) - (1)));
    acc.add_constraint(context, constraint_273_value);

    // bit is 0 or 1.
    let constraint_274_value = eval!(context, (sum_bit_col299) * ((sum_bit_col299) - (1)));
    acc.add_constraint(context, constraint_274_value);

    // bit is 0 or 1.
    let constraint_275_value = eval!(context, (sum_bit_col300) * ((sum_bit_col300) - (1)));
    acc.add_constraint(context, constraint_275_value);

    // bit is 0 or 1.
    let constraint_276_value = eval!(context, (sum_bit_col301) * ((sum_bit_col301) - (1)));
    acc.add_constraint(context, constraint_276_value);

    // bit is 0 or 1.
    let constraint_277_value = eval!(context, (sum_bit_col302) * ((sum_bit_col302) - (1)));
    acc.add_constraint(context, constraint_277_value);

    // bit is 0 or 1.
    let constraint_278_value = eval!(context, (sum_bit_col303) * ((sum_bit_col303) - (1)));
    acc.add_constraint(context, constraint_278_value);

    // bit is 0 or 1.
    let constraint_279_value = eval!(context, (sum_bit_col304) * ((sum_bit_col304) - (1)));
    acc.add_constraint(context, constraint_279_value);

    // bit is 0 or 1.
    let constraint_280_value =
        eval!(context, (carry_hi_bit_col305) * ((carry_hi_bit_col305) - (1)));
    acc.add_constraint(context, constraint_280_value);

    // bit is 0 or 1.
    let constraint_281_value =
        eval!(context, (carry_hi_bit_col306) * ((carry_hi_bit_col306) - (1)));
    acc.add_constraint(context, constraint_281_value);

    // bit is 0 or 1.
    let constraint_282_value =
        eval!(context, (carry_hi_bit_col307) * ((carry_hi_bit_col307) - (1)));
    acc.add_constraint(context, constraint_282_value);

    // sum high equation.
    let constraint_283_value = eval!(
        context,
        (((((((((input_state_in_7_limb_1_col15)
            + ((((((((((((((((((((sha256_bit_col158)
                + (sha256_bit_col163))
                + (sha256_bit_col145))
                - ((2)
                    * ((((sha256_bit_col158) * (sha256_bit_col163))
                        + ((sha256_bit_col163) * (sha256_bit_col145)))
                        + ((sha256_bit_col145) * (sha256_bit_col158)))))
                + ((((4) * (sha256_bit_col158)) * (sha256_bit_col163))
                    * (sha256_bit_col145)))
                + ((((((sha256_bit_col159) + (sha256_bit_col164))
                    + (sha256_bit_col146))
                    - ((2)
                        * ((((sha256_bit_col159)
                            * (sha256_bit_col164))
                            + ((sha256_bit_col164)
                                * (sha256_bit_col146)))
                            + ((sha256_bit_col146)
                                * (sha256_bit_col159)))))
                    + ((((4) * (sha256_bit_col159))
                        * (sha256_bit_col164))
                        * (sha256_bit_col146)))
                    * (2)))
                + ((((((sha256_bit_col160) + (sha256_bit_col165))
                    + (sha256_bit_col147))
                    - ((2)
                        * ((((sha256_bit_col160) * (sha256_bit_col165))
                            + ((sha256_bit_col165)
                                * (sha256_bit_col147)))
                            + ((sha256_bit_col147)
                                * (sha256_bit_col160)))))
                    + ((((4) * (sha256_bit_col160)) * (sha256_bit_col165))
                        * (sha256_bit_col147)))
                    * (4)))
                + ((((((sha256_bit_col161) + (sha256_bit_col166))
                    + (sha256_bit_col148))
                    - ((2)
                        * ((((sha256_bit_col161) * (sha256_bit_col166))
                            + ((sha256_bit_col166)
                                * (sha256_bit_col148)))
                            + ((sha256_bit_col148) * (sha256_bit_col161)))))
                    + ((((4) * (sha256_bit_col161)) * (sha256_bit_col166))
                        * (sha256_bit_col148)))
                    * (8)))
                + ((((((sha256_bit_col162) + (sha256_bit_col167))
                    + (sha256_bit_col149))
                    - ((2)
                        * ((((sha256_bit_col162) * (sha256_bit_col167))
                            + ((sha256_bit_col167) * (sha256_bit_col149)))
                            + ((sha256_bit_col149) * (sha256_bit_col162)))))
                    + ((((4) * (sha256_bit_col162)) * (sha256_bit_col167))
                        * (sha256_bit_col149)))
                    * (16)))
                + ((((((sha256_bit_col163) + (sha256_bit_col136))
                    + (sha256_bit_col150))
                    - ((2)
                        * ((((sha256_bit_col163) * (sha256_bit_col136))
                            + ((sha256_bit_col136) * (sha256_bit_col150)))
                            + ((sha256_bit_col150) * (sha256_bit_col163)))))
                    + ((((4) * (sha256_bit_col163)) * (sha256_bit_col136))
                        * (sha256_bit_col150)))
                    * (32)))
                + ((((((sha256_bit_col164) + (sha256_bit_col137))
                    + (sha256_bit_col151))
                    - ((2)
                        * ((((sha256_bit_col164) * (sha256_bit_col137))
                            + ((sha256_bit_col137) * (sha256_bit_col151)))
                            + ((sha256_bit_col151) * (sha256_bit_col164)))))
                    + ((((4) * (sha256_bit_col164)) * (sha256_bit_col137))
                        * (sha256_bit_col151)))
                    * (64)))
                + ((((((sha256_bit_col165) + (sha256_bit_col138))
                    + (sha256_bit_col152))
                    - ((2)
                        * ((((sha256_bit_col165) * (sha256_bit_col138))
                            + ((sha256_bit_col138) * (sha256_bit_col152)))
                            + ((sha256_bit_col152) * (sha256_bit_col165)))))
                    + ((((4) * (sha256_bit_col165)) * (sha256_bit_col138))
                        * (sha256_bit_col152)))
                    * (128)))
                + ((((((sha256_bit_col166) + (sha256_bit_col139))
                    + (sha256_bit_col153))
                    - ((2)
                        * ((((sha256_bit_col166) * (sha256_bit_col139))
                            + ((sha256_bit_col139) * (sha256_bit_col153)))
                            + ((sha256_bit_col153) * (sha256_bit_col166)))))
                    + ((((4) * (sha256_bit_col166)) * (sha256_bit_col139))
                        * (sha256_bit_col153)))
                    * (256)))
                + ((((((sha256_bit_col167) + (sha256_bit_col140))
                    + (sha256_bit_col154))
                    - ((2)
                        * ((((sha256_bit_col167) * (sha256_bit_col140))
                            + ((sha256_bit_col140) * (sha256_bit_col154)))
                            + ((sha256_bit_col154) * (sha256_bit_col167)))))
                    + ((((4) * (sha256_bit_col167)) * (sha256_bit_col140))
                        * (sha256_bit_col154)))
                    * (512)))
                + ((((((sha256_bit_col136) + (sha256_bit_col141))
                    + (sha256_bit_col155))
                    - ((2)
                        * ((((sha256_bit_col136) * (sha256_bit_col141))
                            + ((sha256_bit_col141) * (sha256_bit_col155)))
                            + ((sha256_bit_col155) * (sha256_bit_col136)))))
                    + ((((4) * (sha256_bit_col136)) * (sha256_bit_col141))
                        * (sha256_bit_col155)))
                    * (1024)))
                + ((((((sha256_bit_col137) + (sha256_bit_col142))
                    + (sha256_bit_col156))
                    - ((2)
                        * ((((sha256_bit_col137) * (sha256_bit_col142))
                            + ((sha256_bit_col142) * (sha256_bit_col156)))
                            + ((sha256_bit_col156) * (sha256_bit_col137)))))
                    + ((((4) * (sha256_bit_col137)) * (sha256_bit_col142))
                        * (sha256_bit_col156)))
                    * (2048)))
                + ((((((sha256_bit_col138) + (sha256_bit_col143))
                    + (sha256_bit_col157))
                    - ((2)
                        * ((((sha256_bit_col138) * (sha256_bit_col143))
                            + ((sha256_bit_col143) * (sha256_bit_col157)))
                            + ((sha256_bit_col157) * (sha256_bit_col138)))))
                    + ((((4) * (sha256_bit_col138)) * (sha256_bit_col143))
                        * (sha256_bit_col157)))
                    * (4096)))
                + ((((((sha256_bit_col139) + (sha256_bit_col144))
                    + (sha256_bit_col158))
                    - ((2)
                        * ((((sha256_bit_col139) * (sha256_bit_col144))
                            + ((sha256_bit_col144) * (sha256_bit_col158)))
                            + ((sha256_bit_col158) * (sha256_bit_col139)))))
                    + ((((4) * (sha256_bit_col139)) * (sha256_bit_col144))
                        * (sha256_bit_col158)))
                    * (8192)))
                + ((((((sha256_bit_col140) + (sha256_bit_col145))
                    + (sha256_bit_col159))
                    - ((2)
                        * ((((sha256_bit_col140) * (sha256_bit_col145))
                            + ((sha256_bit_col145) * (sha256_bit_col159)))
                            + ((sha256_bit_col159) * (sha256_bit_col140)))))
                    + ((((4) * (sha256_bit_col140)) * (sha256_bit_col145))
                        * (sha256_bit_col159)))
                    * (16384)))
                + ((((((sha256_bit_col141) + (sha256_bit_col146))
                    + (sha256_bit_col160))
                    - ((2)
                        * ((((sha256_bit_col141) * (sha256_bit_col146))
                            + ((sha256_bit_col146) * (sha256_bit_col160)))
                            + ((sha256_bit_col160) * (sha256_bit_col141)))))
                    + ((((4) * (sha256_bit_col141)) * (sha256_bit_col146))
                        * (sha256_bit_col160)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col216)
                + ((sha256_bit_col152)
                    * ((sha256_bit_col184) - (sha256_bit_col216))))
                + (((sha256_bit_col217)
                    + ((sha256_bit_col153)
                        * ((sha256_bit_col185) - (sha256_bit_col217))))
                    * (2)))
                + (((sha256_bit_col218)
                    + ((sha256_bit_col154)
                        * ((sha256_bit_col186) - (sha256_bit_col218))))
                    * (4)))
                + (((sha256_bit_col219)
                    + ((sha256_bit_col155)
                        * ((sha256_bit_col187) - (sha256_bit_col219))))
                    * (8)))
                + (((sha256_bit_col220)
                    + ((sha256_bit_col156)
                        * ((sha256_bit_col188) - (sha256_bit_col220))))
                    * (16)))
                + (((sha256_bit_col221)
                    + ((sha256_bit_col157)
                        * ((sha256_bit_col189) - (sha256_bit_col221))))
                    * (32)))
                + (((sha256_bit_col222)
                    + ((sha256_bit_col158)
                        * ((sha256_bit_col190) - (sha256_bit_col222))))
                    * (64)))
                + (((sha256_bit_col223)
                    + ((sha256_bit_col159)
                        * ((sha256_bit_col191) - (sha256_bit_col223))))
                    * (128)))
                + (((sha256_bit_col224)
                    + ((sha256_bit_col160)
                        * ((sha256_bit_col192) - (sha256_bit_col224))))
                    * (256)))
                + (((sha256_bit_col225)
                    + ((sha256_bit_col161)
                        * ((sha256_bit_col193) - (sha256_bit_col225))))
                    * (512)))
                + (((sha256_bit_col226)
                    + ((sha256_bit_col162)
                        * ((sha256_bit_col194) - (sha256_bit_col226))))
                    * (1024)))
                + (((sha256_bit_col227)
                    + ((sha256_bit_col163)
                        * ((sha256_bit_col195) - (sha256_bit_col227))))
                    * (2048)))
                + (((sha256_bit_col228)
                    + ((sha256_bit_col164)
                        * ((sha256_bit_col196) - (sha256_bit_col228))))
                    * (4096)))
                + (((sha256_bit_col229)
                    + ((sha256_bit_col165)
                        * ((sha256_bit_col197) - (sha256_bit_col229))))
                    * (8192)))
                + (((sha256_bit_col230)
                    + ((sha256_bit_col166)
                        * ((sha256_bit_col198) - (sha256_bit_col230))))
                    * (16384)))
                + (((sha256_bit_col231)
                    + ((sha256_bit_col167) * ((sha256_bit_col199) - (sha256_bit_col231))))
                    * (32768))))
            + (sha256_rounds_k_hi_0))
            + (input_w_0_limb_1_col17))
            + ((((((((((((((((((((sha256_bit_col58) + (sha256_bit_col69))
                + (sha256_bit_col46))
                - ((2)
                    * ((((sha256_bit_col58) * (sha256_bit_col69))
                        + ((sha256_bit_col69) * (sha256_bit_col46)))
                        + ((sha256_bit_col46) * (sha256_bit_col58)))))
                + ((((4) * (sha256_bit_col58)) * (sha256_bit_col69))
                    * (sha256_bit_col46)))
                + ((((((sha256_bit_col59) + (sha256_bit_col70))
                    + (sha256_bit_col47))
                    - ((2)
                        * ((((sha256_bit_col59) * (sha256_bit_col70))
                            + ((sha256_bit_col70) * (sha256_bit_col47)))
                            + ((sha256_bit_col47) * (sha256_bit_col59)))))
                    + ((((4) * (sha256_bit_col59)) * (sha256_bit_col70))
                        * (sha256_bit_col47)))
                    * (2)))
                + ((((((sha256_bit_col60) + (sha256_bit_col71))
                    + (sha256_bit_col48))
                    - ((2)
                        * ((((sha256_bit_col60) * (sha256_bit_col71))
                            + ((sha256_bit_col71) * (sha256_bit_col48)))
                            + ((sha256_bit_col48) * (sha256_bit_col60)))))
                    + ((((4) * (sha256_bit_col60)) * (sha256_bit_col71))
                        * (sha256_bit_col48)))
                    * (4)))
                + ((((((sha256_bit_col61) + (sha256_bit_col40))
                    + (sha256_bit_col49))
                    - ((2)
                        * ((((sha256_bit_col61) * (sha256_bit_col40))
                            + ((sha256_bit_col40) * (sha256_bit_col49)))
                            + ((sha256_bit_col49) * (sha256_bit_col61)))))
                    + ((((4) * (sha256_bit_col61)) * (sha256_bit_col40))
                        * (sha256_bit_col49)))
                    * (8)))
                + ((((((sha256_bit_col62) + (sha256_bit_col41))
                    + (sha256_bit_col50))
                    - ((2)
                        * ((((sha256_bit_col62) * (sha256_bit_col41))
                            + ((sha256_bit_col41) * (sha256_bit_col50)))
                            + ((sha256_bit_col50) * (sha256_bit_col62)))))
                    + ((((4) * (sha256_bit_col62)) * (sha256_bit_col41))
                        * (sha256_bit_col50)))
                    * (16)))
                + ((((((sha256_bit_col63) + (sha256_bit_col42))
                    + (sha256_bit_col51))
                    - ((2)
                        * ((((sha256_bit_col63) * (sha256_bit_col42))
                            + ((sha256_bit_col42) * (sha256_bit_col51)))
                            + ((sha256_bit_col51) * (sha256_bit_col63)))))
                    + ((((4) * (sha256_bit_col63)) * (sha256_bit_col42))
                        * (sha256_bit_col51)))
                    * (32)))
                + ((((((sha256_bit_col64) + (sha256_bit_col43))
                    + (sha256_bit_col52))
                    - ((2)
                        * ((((sha256_bit_col64) * (sha256_bit_col43))
                            + ((sha256_bit_col43) * (sha256_bit_col52)))
                            + ((sha256_bit_col52) * (sha256_bit_col64)))))
                    + ((((4) * (sha256_bit_col64)) * (sha256_bit_col43))
                        * (sha256_bit_col52)))
                    * (64)))
                + ((((((sha256_bit_col65) + (sha256_bit_col44))
                    + (sha256_bit_col53))
                    - ((2)
                        * ((((sha256_bit_col65) * (sha256_bit_col44))
                            + ((sha256_bit_col44) * (sha256_bit_col53)))
                            + ((sha256_bit_col53) * (sha256_bit_col65)))))
                    + ((((4) * (sha256_bit_col65)) * (sha256_bit_col44))
                        * (sha256_bit_col53)))
                    * (128)))
                + ((((((sha256_bit_col66) + (sha256_bit_col45))
                    + (sha256_bit_col54))
                    - ((2)
                        * ((((sha256_bit_col66) * (sha256_bit_col45))
                            + ((sha256_bit_col45) * (sha256_bit_col54)))
                            + ((sha256_bit_col54) * (sha256_bit_col66)))))
                    + ((((4) * (sha256_bit_col66)) * (sha256_bit_col45))
                        * (sha256_bit_col54)))
                    * (256)))
                + ((((((sha256_bit_col67) + (sha256_bit_col46)) + (sha256_bit_col55))
                    - ((2)
                        * ((((sha256_bit_col67) * (sha256_bit_col46))
                            + ((sha256_bit_col46) * (sha256_bit_col55)))
                            + ((sha256_bit_col55) * (sha256_bit_col67)))))
                    + ((((4) * (sha256_bit_col67)) * (sha256_bit_col46))
                        * (sha256_bit_col55)))
                    * (512)))
                + ((((((sha256_bit_col68) + (sha256_bit_col47)) + (sha256_bit_col56))
                    - ((2)
                        * ((((sha256_bit_col68) * (sha256_bit_col47))
                            + ((sha256_bit_col47) * (sha256_bit_col56)))
                            + ((sha256_bit_col56) * (sha256_bit_col68)))))
                    + ((((4) * (sha256_bit_col68)) * (sha256_bit_col47))
                        * (sha256_bit_col56)))
                    * (1024)))
                + ((((((sha256_bit_col69) + (sha256_bit_col48)) + (sha256_bit_col57))
                    - ((2)
                        * ((((sha256_bit_col69) * (sha256_bit_col48))
                            + ((sha256_bit_col48) * (sha256_bit_col57)))
                            + ((sha256_bit_col57) * (sha256_bit_col69)))))
                    + ((((4) * (sha256_bit_col69)) * (sha256_bit_col48))
                        * (sha256_bit_col57)))
                    * (2048)))
                + ((((((sha256_bit_col70) + (sha256_bit_col49)) + (sha256_bit_col58))
                    - ((2)
                        * ((((sha256_bit_col70) * (sha256_bit_col49))
                            + ((sha256_bit_col49) * (sha256_bit_col58)))
                            + ((sha256_bit_col58) * (sha256_bit_col70)))))
                    + ((((4) * (sha256_bit_col70)) * (sha256_bit_col49))
                        * (sha256_bit_col58)))
                    * (4096)))
                + ((((((sha256_bit_col71) + (sha256_bit_col50)) + (sha256_bit_col59))
                    - ((2)
                        * ((((sha256_bit_col71) * (sha256_bit_col50))
                            + ((sha256_bit_col50) * (sha256_bit_col59)))
                            + ((sha256_bit_col59) * (sha256_bit_col71)))))
                    + ((((4) * (sha256_bit_col71)) * (sha256_bit_col50))
                        * (sha256_bit_col59)))
                    * (8192)))
                + ((((((sha256_bit_col40) + (sha256_bit_col51)) + (sha256_bit_col60))
                    - ((2)
                        * ((((sha256_bit_col40) * (sha256_bit_col51))
                            + ((sha256_bit_col51) * (sha256_bit_col60)))
                            + ((sha256_bit_col60) * (sha256_bit_col40)))))
                    + ((((4) * (sha256_bit_col40)) * (sha256_bit_col51))
                        * (sha256_bit_col60)))
                    * (16384)))
                + ((((((sha256_bit_col41) + (sha256_bit_col52)) + (sha256_bit_col61))
                    - ((2)
                        * ((((sha256_bit_col41) * (sha256_bit_col52))
                            + ((sha256_bit_col52) * (sha256_bit_col61)))
                            + ((sha256_bit_col61) * (sha256_bit_col41)))))
                    + ((((4) * (sha256_bit_col41)) * (sha256_bit_col52))
                        * (sha256_bit_col61)))
                    * (32768))))
            + ((((((((((((((((((((sha256_bit_col56) * (sha256_bit_col88))
                + ((sha256_bit_col88) * (sha256_bit_col120)))
                + ((sha256_bit_col120) * (sha256_bit_col56)))
                - ((((2) * (sha256_bit_col56)) * (sha256_bit_col88))
                    * (sha256_bit_col120)))
                + ((((((sha256_bit_col57) * (sha256_bit_col89))
                    + ((sha256_bit_col89) * (sha256_bit_col121)))
                    + ((sha256_bit_col121) * (sha256_bit_col57)))
                    - ((((2) * (sha256_bit_col57)) * (sha256_bit_col89))
                        * (sha256_bit_col121)))
                    * (2)))
                + ((((((sha256_bit_col58) * (sha256_bit_col90))
                    + ((sha256_bit_col90) * (sha256_bit_col122)))
                    + ((sha256_bit_col122) * (sha256_bit_col58)))
                    - ((((2) * (sha256_bit_col58)) * (sha256_bit_col90))
                        * (sha256_bit_col122)))
                    * (4)))
                + ((((((sha256_bit_col59) * (sha256_bit_col91))
                    + ((sha256_bit_col91) * (sha256_bit_col123)))
                    + ((sha256_bit_col123) * (sha256_bit_col59)))
                    - ((((2) * (sha256_bit_col59)) * (sha256_bit_col91))
                        * (sha256_bit_col123)))
                    * (8)))
                + ((((((sha256_bit_col60) * (sha256_bit_col92))
                    + ((sha256_bit_col92) * (sha256_bit_col124)))
                    + ((sha256_bit_col124) * (sha256_bit_col60)))
                    - ((((2) * (sha256_bit_col60)) * (sha256_bit_col92))
                        * (sha256_bit_col124)))
                    * (16)))
                + ((((((sha256_bit_col61) * (sha256_bit_col93))
                    + ((sha256_bit_col93) * (sha256_bit_col125)))
                    + ((sha256_bit_col125) * (sha256_bit_col61)))
                    - ((((2) * (sha256_bit_col61)) * (sha256_bit_col93))
                        * (sha256_bit_col125)))
                    * (32)))
                + ((((((sha256_bit_col62) * (sha256_bit_col94))
                    + ((sha256_bit_col94) * (sha256_bit_col126)))
                    + ((sha256_bit_col126) * (sha256_bit_col62)))
                    - ((((2) * (sha256_bit_col62)) * (sha256_bit_col94))
                        * (sha256_bit_col126)))
                    * (64)))
                + ((((((sha256_bit_col63) * (sha256_bit_col95))
                    + ((sha256_bit_col95) * (sha256_bit_col127)))
                    + ((sha256_bit_col127) * (sha256_bit_col63)))
                    - ((((2) * (sha256_bit_col63)) * (sha256_bit_col95))
                        * (sha256_bit_col127)))
                    * (128)))
                + ((((((sha256_bit_col64) * (sha256_bit_col96))
                    + ((sha256_bit_col96) * (sha256_bit_col128)))
                    + ((sha256_bit_col128) * (sha256_bit_col64)))
                    - ((((2) * (sha256_bit_col64)) * (sha256_bit_col96))
                        * (sha256_bit_col128)))
                    * (256)))
                + ((((((sha256_bit_col65) * (sha256_bit_col97))
                    + ((sha256_bit_col97) * (sha256_bit_col129)))
                    + ((sha256_bit_col129) * (sha256_bit_col65)))
                    - ((((2) * (sha256_bit_col65)) * (sha256_bit_col97))
                        * (sha256_bit_col129)))
                    * (512)))
                + ((((((sha256_bit_col66) * (sha256_bit_col98))
                    + ((sha256_bit_col98) * (sha256_bit_col130)))
                    + ((sha256_bit_col130) * (sha256_bit_col66)))
                    - ((((2) * (sha256_bit_col66)) * (sha256_bit_col98))
                        * (sha256_bit_col130)))
                    * (1024)))
                + ((((((sha256_bit_col67) * (sha256_bit_col99))
                    + ((sha256_bit_col99) * (sha256_bit_col131)))
                    + ((sha256_bit_col131) * (sha256_bit_col67)))
                    - ((((2) * (sha256_bit_col67)) * (sha256_bit_col99))
                        * (sha256_bit_col131)))
                    * (2048)))
                + ((((((sha256_bit_col68) * (sha256_bit_col100))
                    + ((sha256_bit_col100) * (sha256_bit_col132)))
                    + ((sha256_bit_col132) * (sha256_bit_col68)))
                    - ((((2) * (sha256_bit_col68)) * (sha256_bit_col100))
                        * (sha256_bit_col132)))
                    * (4096)))
                + ((((((sha256_bit_col69) * (sha256_bit_col101))
                    + ((sha256_bit_col101) * (sha256_bit_col133)))
                    + ((sha256_bit_col133) * (sha256_bit_col69)))
                    - ((((2) * (sha256_bit_col69)) * (sha256_bit_col101))
                        * (sha256_bit_col133)))
                    * (8192)))
                + ((((((sha256_bit_col70) * (sha256_bit_col102))
                    + ((sha256_bit_col102) * (sha256_bit_col134)))
                    + ((sha256_bit_col134) * (sha256_bit_col70)))
                    - ((((2) * (sha256_bit_col70)) * (sha256_bit_col102))
                        * (sha256_bit_col134)))
                    * (16384)))
                + ((((((sha256_bit_col71) * (sha256_bit_col103))
                    + ((sha256_bit_col103) * (sha256_bit_col135)))
                    + ((sha256_bit_col135) * (sha256_bit_col71)))
                    - ((((2) * (sha256_bit_col71)) * (sha256_bit_col103))
                        * (sha256_bit_col135)))
                    * (32768))))
            + (((carry_lo_bit_col286) + ((carry_lo_bit_col287) * (2)))
                + ((carry_lo_bit_col288) * (4))))
            - ((((((((((((((((sum_bit_col289) + ((sum_bit_col290) * (2)))
                + ((sum_bit_col291) * (4)))
                + ((sum_bit_col292) * (8)))
                + ((sum_bit_col293) * (16)))
                + ((sum_bit_col294) * (32)))
                + ((sum_bit_col295) * (64)))
                + ((sum_bit_col296) * (128)))
                + ((sum_bit_col297) * (256)))
                + ((sum_bit_col298) * (512)))
                + ((sum_bit_col299) * (1024)))
                + ((sum_bit_col300) * (2048)))
                + ((sum_bit_col301) * (4096)))
                + ((sum_bit_col302) * (8192)))
                + ((sum_bit_col303) * (16384)))
                + ((sum_bit_col304) * (32768))))
            - ((65536)
                * (((carry_hi_bit_col305) + ((carry_hi_bit_col306) * (2)))
                    + ((carry_hi_bit_col307) * (4))))
    );
    acc.add_constraint(context, constraint_283_value);

    // bit is 0 or 1.
    let constraint_284_value = eval!(context, (sum_bit_col308) * ((sum_bit_col308) - (1)));
    acc.add_constraint(context, constraint_284_value);

    // bit is 0 or 1.
    let constraint_285_value = eval!(context, (sum_bit_col309) * ((sum_bit_col309) - (1)));
    acc.add_constraint(context, constraint_285_value);

    // bit is 0 or 1.
    let constraint_286_value = eval!(context, (sum_bit_col310) * ((sum_bit_col310) - (1)));
    acc.add_constraint(context, constraint_286_value);

    // bit is 0 or 1.
    let constraint_287_value = eval!(context, (sum_bit_col311) * ((sum_bit_col311) - (1)));
    acc.add_constraint(context, constraint_287_value);

    // bit is 0 or 1.
    let constraint_288_value = eval!(context, (sum_bit_col312) * ((sum_bit_col312) - (1)));
    acc.add_constraint(context, constraint_288_value);

    // bit is 0 or 1.
    let constraint_289_value = eval!(context, (sum_bit_col313) * ((sum_bit_col313) - (1)));
    acc.add_constraint(context, constraint_289_value);

    // bit is 0 or 1.
    let constraint_290_value = eval!(context, (sum_bit_col314) * ((sum_bit_col314) - (1)));
    acc.add_constraint(context, constraint_290_value);

    // bit is 0 or 1.
    let constraint_291_value = eval!(context, (sum_bit_col315) * ((sum_bit_col315) - (1)));
    acc.add_constraint(context, constraint_291_value);

    // bit is 0 or 1.
    let constraint_292_value = eval!(context, (sum_bit_col316) * ((sum_bit_col316) - (1)));
    acc.add_constraint(context, constraint_292_value);

    // bit is 0 or 1.
    let constraint_293_value = eval!(context, (sum_bit_col317) * ((sum_bit_col317) - (1)));
    acc.add_constraint(context, constraint_293_value);

    // bit is 0 or 1.
    let constraint_294_value = eval!(context, (sum_bit_col318) * ((sum_bit_col318) - (1)));
    acc.add_constraint(context, constraint_294_value);

    // bit is 0 or 1.
    let constraint_295_value = eval!(context, (sum_bit_col319) * ((sum_bit_col319) - (1)));
    acc.add_constraint(context, constraint_295_value);

    // bit is 0 or 1.
    let constraint_296_value = eval!(context, (sum_bit_col320) * ((sum_bit_col320) - (1)));
    acc.add_constraint(context, constraint_296_value);

    // bit is 0 or 1.
    let constraint_297_value = eval!(context, (sum_bit_col321) * ((sum_bit_col321) - (1)));
    acc.add_constraint(context, constraint_297_value);

    // bit is 0 or 1.
    let constraint_298_value = eval!(context, (sum_bit_col322) * ((sum_bit_col322) - (1)));
    acc.add_constraint(context, constraint_298_value);

    // bit is 0 or 1.
    let constraint_299_value = eval!(context, (sum_bit_col323) * ((sum_bit_col323) - (1)));
    acc.add_constraint(context, constraint_299_value);

    // bit is 0 or 1.
    let constraint_300_value =
        eval!(context, (carry_lo_bit_col324) * ((carry_lo_bit_col324) - (1)));
    acc.add_constraint(context, constraint_300_value);

    // bit is 0 or 1.
    let constraint_301_value =
        eval!(context, (carry_lo_bit_col325) * ((carry_lo_bit_col325) - (1)));
    acc.add_constraint(context, constraint_301_value);

    // bit is 0 or 1.
    let constraint_302_value =
        eval!(context, (carry_lo_bit_col326) * ((carry_lo_bit_col326) - (1)));
    acc.add_constraint(context, constraint_302_value);

    // sum low equation.
    let constraint_303_value = eval!(
        context,
        ((((((((((((((((((((((sha256_bit_col104) + ((sha256_bit_col105) * (2)))
            + ((sha256_bit_col106) * (4)))
            + ((sha256_bit_col107) * (8)))
            + ((sha256_bit_col108) * (16)))
            + ((sha256_bit_col109) * (32)))
            + ((sha256_bit_col110) * (64)))
            + ((sha256_bit_col111) * (128)))
            + ((sha256_bit_col112) * (256)))
            + ((sha256_bit_col113) * (512)))
            + ((sha256_bit_col114) * (1024)))
            + ((sha256_bit_col115) * (2048)))
            + ((sha256_bit_col116) * (4096)))
            + ((sha256_bit_col117) * (8192)))
            + ((sha256_bit_col118) * (16384)))
            + ((sha256_bit_col119) * (32768)))
            + ((((((((((((((((sha256_bit_col200) + ((sha256_bit_col201) * (2)))
                + ((sha256_bit_col202) * (4)))
                + ((sha256_bit_col203) * (8)))
                + ((sha256_bit_col204) * (16)))
                + ((sha256_bit_col205) * (32)))
                + ((sha256_bit_col206) * (64)))
                + ((sha256_bit_col207) * (128)))
                + ((sha256_bit_col208) * (256)))
                + ((sha256_bit_col209) * (512)))
                + ((sha256_bit_col210) * (1024)))
                + ((sha256_bit_col211) * (2048)))
                + ((sha256_bit_col212) * (4096)))
                + ((sha256_bit_col213) * (8192)))
                + ((sha256_bit_col214) * (16384)))
                + ((sha256_bit_col215) * (32768))))
            + ((((((((((((((((((((sum_bit_col238) + (sum_bit_col243))
                + (sum_bit_col260))
                - ((2)
                    * ((((sum_bit_col238) * (sum_bit_col243))
                        + ((sum_bit_col243) * (sum_bit_col260)))
                        + ((sum_bit_col260) * (sum_bit_col238)))))
                + ((((4) * (sum_bit_col238)) * (sum_bit_col243))
                    * (sum_bit_col260)))
                + ((((((sum_bit_col239) + (sum_bit_col244))
                    + (sum_bit_col261))
                    - ((2)
                        * ((((sum_bit_col239) * (sum_bit_col244))
                            + ((sum_bit_col244) * (sum_bit_col261)))
                            + ((sum_bit_col261) * (sum_bit_col239)))))
                    + ((((4) * (sum_bit_col239)) * (sum_bit_col244))
                        * (sum_bit_col261)))
                    * (2)))
                + ((((((sum_bit_col240) + (sum_bit_col245))
                    + (sum_bit_col262))
                    - ((2)
                        * ((((sum_bit_col240) * (sum_bit_col245))
                            + ((sum_bit_col245) * (sum_bit_col262)))
                            + ((sum_bit_col262) * (sum_bit_col240)))))
                    + ((((4) * (sum_bit_col240)) * (sum_bit_col245))
                        * (sum_bit_col262)))
                    * (4)))
                + ((((((sum_bit_col241) + (sum_bit_col246))
                    + (sum_bit_col263))
                    - ((2)
                        * ((((sum_bit_col241) * (sum_bit_col246))
                            + ((sum_bit_col246) * (sum_bit_col263)))
                            + ((sum_bit_col263) * (sum_bit_col241)))))
                    + ((((4) * (sum_bit_col241)) * (sum_bit_col246))
                        * (sum_bit_col263)))
                    * (8)))
                + ((((((sum_bit_col242) + (sum_bit_col247)) + (sum_bit_col264))
                    - ((2)
                        * ((((sum_bit_col242) * (sum_bit_col247))
                            + ((sum_bit_col247) * (sum_bit_col264)))
                            + ((sum_bit_col264) * (sum_bit_col242)))))
                    + ((((4) * (sum_bit_col242)) * (sum_bit_col247))
                        * (sum_bit_col264)))
                    * (16)))
                + ((((((sum_bit_col243) + (sum_bit_col251)) + (sum_bit_col265))
                    - ((2)
                        * ((((sum_bit_col243) * (sum_bit_col251))
                            + ((sum_bit_col251) * (sum_bit_col265)))
                            + ((sum_bit_col265) * (sum_bit_col243)))))
                    + ((((4) * (sum_bit_col243)) * (sum_bit_col251))
                        * (sum_bit_col265)))
                    * (32)))
                + ((((((sum_bit_col244) + (sum_bit_col252)) + (sum_bit_col266))
                    - ((2)
                        * ((((sum_bit_col244) * (sum_bit_col252))
                            + ((sum_bit_col252) * (sum_bit_col266)))
                            + ((sum_bit_col266) * (sum_bit_col244)))))
                    + ((((4) * (sum_bit_col244)) * (sum_bit_col252))
                        * (sum_bit_col266)))
                    * (64)))
                + ((((((sum_bit_col245) + (sum_bit_col253)) + (sum_bit_col232))
                    - ((2)
                        * ((((sum_bit_col245) * (sum_bit_col253))
                            + ((sum_bit_col253) * (sum_bit_col232)))
                            + ((sum_bit_col232) * (sum_bit_col245)))))
                    + ((((4) * (sum_bit_col245)) * (sum_bit_col253))
                        * (sum_bit_col232)))
                    * (128)))
                + ((((((sum_bit_col246) + (sum_bit_col254)) + (sum_bit_col233))
                    - ((2)
                        * ((((sum_bit_col246) * (sum_bit_col254))
                            + ((sum_bit_col254) * (sum_bit_col233)))
                            + ((sum_bit_col233) * (sum_bit_col246)))))
                    + ((((4) * (sum_bit_col246)) * (sum_bit_col254))
                        * (sum_bit_col233)))
                    * (256)))
                + ((((((sum_bit_col247) + (sum_bit_col255)) + (sum_bit_col234))
                    - ((2)
                        * ((((sum_bit_col247) * (sum_bit_col255))
                            + ((sum_bit_col255) * (sum_bit_col234)))
                            + ((sum_bit_col234) * (sum_bit_col247)))))
                    + ((((4) * (sum_bit_col247)) * (sum_bit_col255))
                        * (sum_bit_col234)))
                    * (512)))
                + ((((((sum_bit_col251) + (sum_bit_col256)) + (sum_bit_col235))
                    - ((2)
                        * ((((sum_bit_col251) * (sum_bit_col256))
                            + ((sum_bit_col256) * (sum_bit_col235)))
                            + ((sum_bit_col235) * (sum_bit_col251)))))
                    + ((((4) * (sum_bit_col251)) * (sum_bit_col256))
                        * (sum_bit_col235)))
                    * (1024)))
                + ((((((sum_bit_col252) + (sum_bit_col257)) + (sum_bit_col236))
                    - ((2)
                        * ((((sum_bit_col252) * (sum_bit_col257))
                            + ((sum_bit_col257) * (sum_bit_col236)))
                            + ((sum_bit_col236) * (sum_bit_col252)))))
                    + ((((4) * (sum_bit_col252)) * (sum_bit_col257))
                        * (sum_bit_col236)))
                    * (2048)))
                + ((((((sum_bit_col253) + (sum_bit_col258)) + (sum_bit_col237))
                    - ((2)
                        * ((((sum_bit_col253) * (sum_bit_col258))
                            + ((sum_bit_col258) * (sum_bit_col237)))
                            + ((sum_bit_col237) * (sum_bit_col253)))))
                    + ((((4) * (sum_bit_col253)) * (sum_bit_col258)) * (sum_bit_col237)))
                    * (4096)))
                + ((((((sum_bit_col254) + (sum_bit_col259)) + (sum_bit_col238))
                    - ((2)
                        * ((((sum_bit_col254) * (sum_bit_col259))
                            + ((sum_bit_col259) * (sum_bit_col238)))
                            + ((sum_bit_col238) * (sum_bit_col254)))))
                    + ((((4) * (sum_bit_col254)) * (sum_bit_col259)) * (sum_bit_col238)))
                    * (8192)))
                + ((((((sum_bit_col255) + (sum_bit_col260)) + (sum_bit_col239))
                    - ((2)
                        * ((((sum_bit_col255) * (sum_bit_col260))
                            + ((sum_bit_col260) * (sum_bit_col239)))
                            + ((sum_bit_col239) * (sum_bit_col255)))))
                    + ((((4) * (sum_bit_col255)) * (sum_bit_col260)) * (sum_bit_col239)))
                    * (16384)))
                + ((((((sum_bit_col256) + (sum_bit_col261)) + (sum_bit_col240))
                    - ((2)
                        * ((((sum_bit_col256) * (sum_bit_col261))
                            + ((sum_bit_col261) * (sum_bit_col240)))
                            + ((sum_bit_col240) * (sum_bit_col256)))))
                    + ((((4) * (sum_bit_col256)) * (sum_bit_col261)) * (sum_bit_col240)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col168)
                + ((sum_bit_col232)
                    * ((sha256_bit_col136) - (sha256_bit_col168))))
                + (((sha256_bit_col169)
                    + ((sum_bit_col233)
                        * ((sha256_bit_col137) - (sha256_bit_col169))))
                    * (2)))
                + (((sha256_bit_col170)
                    + ((sum_bit_col234)
                        * ((sha256_bit_col138) - (sha256_bit_col170))))
                    * (4)))
                + (((sha256_bit_col171)
                    + ((sum_bit_col235)
                        * ((sha256_bit_col139) - (sha256_bit_col171))))
                    * (8)))
                + (((sha256_bit_col172)
                    + ((sum_bit_col236)
                        * ((sha256_bit_col140) - (sha256_bit_col172))))
                    * (16)))
                + (((sha256_bit_col173)
                    + ((sum_bit_col237)
                        * ((sha256_bit_col141) - (sha256_bit_col173))))
                    * (32)))
                + (((sha256_bit_col174)
                    + ((sum_bit_col238)
                        * ((sha256_bit_col142) - (sha256_bit_col174))))
                    * (64)))
                + (((sha256_bit_col175)
                    + ((sum_bit_col239)
                        * ((sha256_bit_col143) - (sha256_bit_col175))))
                    * (128)))
                + (((sha256_bit_col176)
                    + ((sum_bit_col240)
                        * ((sha256_bit_col144) - (sha256_bit_col176))))
                    * (256)))
                + (((sha256_bit_col177)
                    + ((sum_bit_col241) * ((sha256_bit_col145) - (sha256_bit_col177))))
                    * (512)))
                + (((sha256_bit_col178)
                    + ((sum_bit_col242) * ((sha256_bit_col146) - (sha256_bit_col178))))
                    * (1024)))
                + (((sha256_bit_col179)
                    + ((sum_bit_col243) * ((sha256_bit_col147) - (sha256_bit_col179))))
                    * (2048)))
                + (((sha256_bit_col180)
                    + ((sum_bit_col244) * ((sha256_bit_col148) - (sha256_bit_col180))))
                    * (4096)))
                + (((sha256_bit_col181)
                    + ((sum_bit_col245) * ((sha256_bit_col149) - (sha256_bit_col181))))
                    * (8192)))
                + (((sha256_bit_col182)
                    + ((sum_bit_col246) * ((sha256_bit_col150) - (sha256_bit_col182))))
                    * (16384)))
                + (((sha256_bit_col183)
                    + ((sum_bit_col247) * ((sha256_bit_col151) - (sha256_bit_col183))))
                    * (32768))))
            + (sha256_rounds_k_lo_1))
            + (input_w_1_limb_0_col18))
            - ((((((((((((((((sum_bit_col308) + ((sum_bit_col309) * (2)))
                + ((sum_bit_col310) * (4)))
                + ((sum_bit_col311) * (8)))
                + ((sum_bit_col312) * (16)))
                + ((sum_bit_col313) * (32)))
                + ((sum_bit_col314) * (64)))
                + ((sum_bit_col315) * (128)))
                + ((sum_bit_col316) * (256)))
                + ((sum_bit_col317) * (512)))
                + ((sum_bit_col318) * (1024)))
                + ((sum_bit_col319) * (2048)))
                + ((sum_bit_col320) * (4096)))
                + ((sum_bit_col321) * (8192)))
                + ((sum_bit_col322) * (16384)))
                + ((sum_bit_col323) * (32768))))
            - ((65536)
                * (((carry_lo_bit_col324) + ((carry_lo_bit_col325) * (2)))
                    + ((carry_lo_bit_col326) * (4))))
    );
    acc.add_constraint(context, constraint_303_value);

    // bit is 0 or 1.
    let constraint_304_value = eval!(context, (sum_bit_col327) * ((sum_bit_col327) - (1)));
    acc.add_constraint(context, constraint_304_value);

    // bit is 0 or 1.
    let constraint_305_value = eval!(context, (sum_bit_col328) * ((sum_bit_col328) - (1)));
    acc.add_constraint(context, constraint_305_value);

    // bit is 0 or 1.
    let constraint_306_value = eval!(context, (sum_bit_col329) * ((sum_bit_col329) - (1)));
    acc.add_constraint(context, constraint_306_value);

    // bit is 0 or 1.
    let constraint_307_value = eval!(context, (sum_bit_col330) * ((sum_bit_col330) - (1)));
    acc.add_constraint(context, constraint_307_value);

    // bit is 0 or 1.
    let constraint_308_value = eval!(context, (sum_bit_col331) * ((sum_bit_col331) - (1)));
    acc.add_constraint(context, constraint_308_value);

    // bit is 0 or 1.
    let constraint_309_value = eval!(context, (sum_bit_col332) * ((sum_bit_col332) - (1)));
    acc.add_constraint(context, constraint_309_value);

    // bit is 0 or 1.
    let constraint_310_value = eval!(context, (sum_bit_col333) * ((sum_bit_col333) - (1)));
    acc.add_constraint(context, constraint_310_value);

    // bit is 0 or 1.
    let constraint_311_value = eval!(context, (sum_bit_col334) * ((sum_bit_col334) - (1)));
    acc.add_constraint(context, constraint_311_value);

    // bit is 0 or 1.
    let constraint_312_value = eval!(context, (sum_bit_col335) * ((sum_bit_col335) - (1)));
    acc.add_constraint(context, constraint_312_value);

    // bit is 0 or 1.
    let constraint_313_value = eval!(context, (sum_bit_col336) * ((sum_bit_col336) - (1)));
    acc.add_constraint(context, constraint_313_value);

    // bit is 0 or 1.
    let constraint_314_value = eval!(context, (sum_bit_col337) * ((sum_bit_col337) - (1)));
    acc.add_constraint(context, constraint_314_value);

    // bit is 0 or 1.
    let constraint_315_value = eval!(context, (sum_bit_col338) * ((sum_bit_col338) - (1)));
    acc.add_constraint(context, constraint_315_value);

    // bit is 0 or 1.
    let constraint_316_value = eval!(context, (sum_bit_col339) * ((sum_bit_col339) - (1)));
    acc.add_constraint(context, constraint_316_value);

    // bit is 0 or 1.
    let constraint_317_value = eval!(context, (sum_bit_col340) * ((sum_bit_col340) - (1)));
    acc.add_constraint(context, constraint_317_value);

    // bit is 0 or 1.
    let constraint_318_value = eval!(context, (sum_bit_col341) * ((sum_bit_col341) - (1)));
    acc.add_constraint(context, constraint_318_value);

    // bit is 0 or 1.
    let constraint_319_value = eval!(context, (sum_bit_col342) * ((sum_bit_col342) - (1)));
    acc.add_constraint(context, constraint_319_value);

    // bit is 0 or 1.
    let constraint_320_value =
        eval!(context, (carry_hi_bit_col343) * ((carry_hi_bit_col343) - (1)));
    acc.add_constraint(context, constraint_320_value);

    // bit is 0 or 1.
    let constraint_321_value =
        eval!(context, (carry_hi_bit_col344) * ((carry_hi_bit_col344) - (1)));
    acc.add_constraint(context, constraint_321_value);

    // bit is 0 or 1.
    let constraint_322_value =
        eval!(context, (carry_hi_bit_col345) * ((carry_hi_bit_col345) - (1)));
    acc.add_constraint(context, constraint_322_value);

    // sum high equation.
    let constraint_323_value = eval!(
        context,
        (((((((((((((((((((((((sha256_bit_col120)
            + ((sha256_bit_col121) * (2)))
            + ((sha256_bit_col122) * (4)))
            + ((sha256_bit_col123) * (8)))
            + ((sha256_bit_col124) * (16)))
            + ((sha256_bit_col125) * (32)))
            + ((sha256_bit_col126) * (64)))
            + ((sha256_bit_col127) * (128)))
            + ((sha256_bit_col128) * (256)))
            + ((sha256_bit_col129) * (512)))
            + ((sha256_bit_col130) * (1024)))
            + ((sha256_bit_col131) * (2048)))
            + ((sha256_bit_col132) * (4096)))
            + ((sha256_bit_col133) * (8192)))
            + ((sha256_bit_col134) * (16384)))
            + ((sha256_bit_col135) * (32768)))
            + ((((((((((((((((sha256_bit_col216)
                + ((sha256_bit_col217) * (2)))
                + ((sha256_bit_col218) * (4)))
                + ((sha256_bit_col219) * (8)))
                + ((sha256_bit_col220) * (16)))
                + ((sha256_bit_col221) * (32)))
                + ((sha256_bit_col222) * (64)))
                + ((sha256_bit_col223) * (128)))
                + ((sha256_bit_col224) * (256)))
                + ((sha256_bit_col225) * (512)))
                + ((sha256_bit_col226) * (1024)))
                + ((sha256_bit_col227) * (2048)))
                + ((sha256_bit_col228) * (4096)))
                + ((sha256_bit_col229) * (8192)))
                + ((sha256_bit_col230) * (16384)))
                + ((sha256_bit_col231) * (32768))))
            + ((((((((((((((((((((sum_bit_col257) + (sum_bit_col262))
                + (sum_bit_col241))
                - ((2)
                    * ((((sum_bit_col257) * (sum_bit_col262))
                        + ((sum_bit_col262) * (sum_bit_col241)))
                        + ((sum_bit_col241) * (sum_bit_col257)))))
                + ((((4) * (sum_bit_col257)) * (sum_bit_col262))
                    * (sum_bit_col241)))
                + ((((((sum_bit_col258) + (sum_bit_col263))
                    + (sum_bit_col242))
                    - ((2)
                        * ((((sum_bit_col258) * (sum_bit_col263))
                            + ((sum_bit_col263) * (sum_bit_col242)))
                            + ((sum_bit_col242) * (sum_bit_col258)))))
                    + ((((4) * (sum_bit_col258)) * (sum_bit_col263))
                        * (sum_bit_col242)))
                    * (2)))
                + ((((((sum_bit_col259) + (sum_bit_col264))
                    + (sum_bit_col243))
                    - ((2)
                        * ((((sum_bit_col259) * (sum_bit_col264))
                            + ((sum_bit_col264) * (sum_bit_col243)))
                            + ((sum_bit_col243) * (sum_bit_col259)))))
                    + ((((4) * (sum_bit_col259)) * (sum_bit_col264))
                        * (sum_bit_col243)))
                    * (4)))
                + ((((((sum_bit_col260) + (sum_bit_col265))
                    + (sum_bit_col244))
                    - ((2)
                        * ((((sum_bit_col260) * (sum_bit_col265))
                            + ((sum_bit_col265) * (sum_bit_col244)))
                            + ((sum_bit_col244) * (sum_bit_col260)))))
                    + ((((4) * (sum_bit_col260)) * (sum_bit_col265))
                        * (sum_bit_col244)))
                    * (8)))
                + ((((((sum_bit_col261) + (sum_bit_col266))
                    + (sum_bit_col245))
                    - ((2)
                        * ((((sum_bit_col261) * (sum_bit_col266))
                            + ((sum_bit_col266) * (sum_bit_col245)))
                            + ((sum_bit_col245) * (sum_bit_col261)))))
                    + ((((4) * (sum_bit_col261)) * (sum_bit_col266))
                        * (sum_bit_col245)))
                    * (16)))
                + ((((((sum_bit_col262) + (sum_bit_col232)) + (sum_bit_col246))
                    - ((2)
                        * ((((sum_bit_col262) * (sum_bit_col232))
                            + ((sum_bit_col232) * (sum_bit_col246)))
                            + ((sum_bit_col246) * (sum_bit_col262)))))
                    + ((((4) * (sum_bit_col262)) * (sum_bit_col232))
                        * (sum_bit_col246)))
                    * (32)))
                + ((((((sum_bit_col263) + (sum_bit_col233)) + (sum_bit_col247))
                    - ((2)
                        * ((((sum_bit_col263) * (sum_bit_col233))
                            + ((sum_bit_col233) * (sum_bit_col247)))
                            + ((sum_bit_col247) * (sum_bit_col263)))))
                    + ((((4) * (sum_bit_col263)) * (sum_bit_col233))
                        * (sum_bit_col247)))
                    * (64)))
                + ((((((sum_bit_col264) + (sum_bit_col234)) + (sum_bit_col251))
                    - ((2)
                        * ((((sum_bit_col264) * (sum_bit_col234))
                            + ((sum_bit_col234) * (sum_bit_col251)))
                            + ((sum_bit_col251) * (sum_bit_col264)))))
                    + ((((4) * (sum_bit_col264)) * (sum_bit_col234))
                        * (sum_bit_col251)))
                    * (128)))
                + ((((((sum_bit_col265) + (sum_bit_col235)) + (sum_bit_col252))
                    - ((2)
                        * ((((sum_bit_col265) * (sum_bit_col235))
                            + ((sum_bit_col235) * (sum_bit_col252)))
                            + ((sum_bit_col252) * (sum_bit_col265)))))
                    + ((((4) * (sum_bit_col265)) * (sum_bit_col235))
                        * (sum_bit_col252)))
                    * (256)))
                + ((((((sum_bit_col266) + (sum_bit_col236)) + (sum_bit_col253))
                    - ((2)
                        * ((((sum_bit_col266) * (sum_bit_col236))
                            + ((sum_bit_col236) * (sum_bit_col253)))
                            + ((sum_bit_col253) * (sum_bit_col266)))))
                    + ((((4) * (sum_bit_col266)) * (sum_bit_col236))
                        * (sum_bit_col253)))
                    * (512)))
                + ((((((sum_bit_col232) + (sum_bit_col237)) + (sum_bit_col254))
                    - ((2)
                        * ((((sum_bit_col232) * (sum_bit_col237))
                            + ((sum_bit_col237) * (sum_bit_col254)))
                            + ((sum_bit_col254) * (sum_bit_col232)))))
                    + ((((4) * (sum_bit_col232)) * (sum_bit_col237))
                        * (sum_bit_col254)))
                    * (1024)))
                + ((((((sum_bit_col233) + (sum_bit_col238)) + (sum_bit_col255))
                    - ((2)
                        * ((((sum_bit_col233) * (sum_bit_col238))
                            + ((sum_bit_col238) * (sum_bit_col255)))
                            + ((sum_bit_col255) * (sum_bit_col233)))))
                    + ((((4) * (sum_bit_col233)) * (sum_bit_col238))
                        * (sum_bit_col255)))
                    * (2048)))
                + ((((((sum_bit_col234) + (sum_bit_col239)) + (sum_bit_col256))
                    - ((2)
                        * ((((sum_bit_col234) * (sum_bit_col239))
                            + ((sum_bit_col239) * (sum_bit_col256)))
                            + ((sum_bit_col256) * (sum_bit_col234)))))
                    + ((((4) * (sum_bit_col234)) * (sum_bit_col239))
                        * (sum_bit_col256)))
                    * (4096)))
                + ((((((sum_bit_col235) + (sum_bit_col240)) + (sum_bit_col257))
                    - ((2)
                        * ((((sum_bit_col235) * (sum_bit_col240))
                            + ((sum_bit_col240) * (sum_bit_col257)))
                            + ((sum_bit_col257) * (sum_bit_col235)))))
                    + ((((4) * (sum_bit_col235)) * (sum_bit_col240)) * (sum_bit_col257)))
                    * (8192)))
                + ((((((sum_bit_col236) + (sum_bit_col241)) + (sum_bit_col258))
                    - ((2)
                        * ((((sum_bit_col236) * (sum_bit_col241))
                            + ((sum_bit_col241) * (sum_bit_col258)))
                            + ((sum_bit_col258) * (sum_bit_col236)))))
                    + ((((4) * (sum_bit_col236)) * (sum_bit_col241)) * (sum_bit_col258)))
                    * (16384)))
                + ((((((sum_bit_col237) + (sum_bit_col242)) + (sum_bit_col259))
                    - ((2)
                        * ((((sum_bit_col237) * (sum_bit_col242))
                            + ((sum_bit_col242) * (sum_bit_col259)))
                            + ((sum_bit_col259) * (sum_bit_col237)))))
                    + ((((4) * (sum_bit_col237)) * (sum_bit_col242)) * (sum_bit_col259)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col184)
                + ((sum_bit_col251)
                    * ((sha256_bit_col152) - (sha256_bit_col184))))
                + (((sha256_bit_col185)
                    + ((sum_bit_col252)
                        * ((sha256_bit_col153) - (sha256_bit_col185))))
                    * (2)))
                + (((sha256_bit_col186)
                    + ((sum_bit_col253)
                        * ((sha256_bit_col154) - (sha256_bit_col186))))
                    * (4)))
                + (((sha256_bit_col187)
                    + ((sum_bit_col254)
                        * ((sha256_bit_col155) - (sha256_bit_col187))))
                    * (8)))
                + (((sha256_bit_col188)
                    + ((sum_bit_col255)
                        * ((sha256_bit_col156) - (sha256_bit_col188))))
                    * (16)))
                + (((sha256_bit_col189)
                    + ((sum_bit_col256)
                        * ((sha256_bit_col157) - (sha256_bit_col189))))
                    * (32)))
                + (((sha256_bit_col190)
                    + ((sum_bit_col257)
                        * ((sha256_bit_col158) - (sha256_bit_col190))))
                    * (64)))
                + (((sha256_bit_col191)
                    + ((sum_bit_col258)
                        * ((sha256_bit_col159) - (sha256_bit_col191))))
                    * (128)))
                + (((sha256_bit_col192)
                    + ((sum_bit_col259)
                        * ((sha256_bit_col160) - (sha256_bit_col192))))
                    * (256)))
                + (((sha256_bit_col193)
                    + ((sum_bit_col260)
                        * ((sha256_bit_col161) - (sha256_bit_col193))))
                    * (512)))
                + (((sha256_bit_col194)
                    + ((sum_bit_col261) * ((sha256_bit_col162) - (sha256_bit_col194))))
                    * (1024)))
                + (((sha256_bit_col195)
                    + ((sum_bit_col262) * ((sha256_bit_col163) - (sha256_bit_col195))))
                    * (2048)))
                + (((sha256_bit_col196)
                    + ((sum_bit_col263) * ((sha256_bit_col164) - (sha256_bit_col196))))
                    * (4096)))
                + (((sha256_bit_col197)
                    + ((sum_bit_col264) * ((sha256_bit_col165) - (sha256_bit_col197))))
                    * (8192)))
                + (((sha256_bit_col198)
                    + ((sum_bit_col265) * ((sha256_bit_col166) - (sha256_bit_col198))))
                    * (16384)))
                + (((sha256_bit_col199)
                    + ((sum_bit_col266) * ((sha256_bit_col167) - (sha256_bit_col199))))
                    * (32768))))
            + (sha256_rounds_k_hi_1))
            + (input_w_1_limb_1_col19))
            + (((carry_lo_bit_col324) + ((carry_lo_bit_col325) * (2)))
                + ((carry_lo_bit_col326) * (4))))
            - ((((((((((((((((sum_bit_col327) + ((sum_bit_col328) * (2)))
                + ((sum_bit_col329) * (4)))
                + ((sum_bit_col330) * (8)))
                + ((sum_bit_col331) * (16)))
                + ((sum_bit_col332) * (32)))
                + ((sum_bit_col333) * (64)))
                + ((sum_bit_col334) * (128)))
                + ((sum_bit_col335) * (256)))
                + ((sum_bit_col336) * (512)))
                + ((sum_bit_col337) * (1024)))
                + ((sum_bit_col338) * (2048)))
                + ((sum_bit_col339) * (4096)))
                + ((sum_bit_col340) * (8192)))
                + ((sum_bit_col341) * (16384)))
                + ((sum_bit_col342) * (32768))))
            - ((65536)
                * (((carry_hi_bit_col343) + ((carry_hi_bit_col344) * (2)))
                    + ((carry_hi_bit_col345) * (4))))
    );
    acc.add_constraint(context, constraint_323_value);

    // bit is 0 or 1.
    let constraint_324_value = eval!(context, (sum_bit_col346) * ((sum_bit_col346) - (1)));
    acc.add_constraint(context, constraint_324_value);

    // bit is 0 or 1.
    let constraint_325_value = eval!(context, (sum_bit_col347) * ((sum_bit_col347) - (1)));
    acc.add_constraint(context, constraint_325_value);

    // bit is 0 or 1.
    let constraint_326_value = eval!(context, (sum_bit_col348) * ((sum_bit_col348) - (1)));
    acc.add_constraint(context, constraint_326_value);

    // bit is 0 or 1.
    let constraint_327_value = eval!(context, (sum_bit_col349) * ((sum_bit_col349) - (1)));
    acc.add_constraint(context, constraint_327_value);

    // bit is 0 or 1.
    let constraint_328_value = eval!(context, (sum_bit_col350) * ((sum_bit_col350) - (1)));
    acc.add_constraint(context, constraint_328_value);

    // bit is 0 or 1.
    let constraint_329_value = eval!(context, (sum_bit_col351) * ((sum_bit_col351) - (1)));
    acc.add_constraint(context, constraint_329_value);

    // bit is 0 or 1.
    let constraint_330_value = eval!(context, (sum_bit_col352) * ((sum_bit_col352) - (1)));
    acc.add_constraint(context, constraint_330_value);

    // bit is 0 or 1.
    let constraint_331_value = eval!(context, (sum_bit_col353) * ((sum_bit_col353) - (1)));
    acc.add_constraint(context, constraint_331_value);

    // bit is 0 or 1.
    let constraint_332_value = eval!(context, (sum_bit_col354) * ((sum_bit_col354) - (1)));
    acc.add_constraint(context, constraint_332_value);

    // bit is 0 or 1.
    let constraint_333_value = eval!(context, (sum_bit_col355) * ((sum_bit_col355) - (1)));
    acc.add_constraint(context, constraint_333_value);

    // bit is 0 or 1.
    let constraint_334_value = eval!(context, (sum_bit_col356) * ((sum_bit_col356) - (1)));
    acc.add_constraint(context, constraint_334_value);

    // bit is 0 or 1.
    let constraint_335_value = eval!(context, (sum_bit_col357) * ((sum_bit_col357) - (1)));
    acc.add_constraint(context, constraint_335_value);

    // bit is 0 or 1.
    let constraint_336_value = eval!(context, (sum_bit_col358) * ((sum_bit_col358) - (1)));
    acc.add_constraint(context, constraint_336_value);

    // bit is 0 or 1.
    let constraint_337_value = eval!(context, (sum_bit_col359) * ((sum_bit_col359) - (1)));
    acc.add_constraint(context, constraint_337_value);

    // bit is 0 or 1.
    let constraint_338_value = eval!(context, (sum_bit_col360) * ((sum_bit_col360) - (1)));
    acc.add_constraint(context, constraint_338_value);

    // bit is 0 or 1.
    let constraint_339_value = eval!(context, (sum_bit_col361) * ((sum_bit_col361) - (1)));
    acc.add_constraint(context, constraint_339_value);

    // bit is 0 or 1.
    let constraint_340_value =
        eval!(context, (carry_lo_bit_col362) * ((carry_lo_bit_col362) - (1)));
    acc.add_constraint(context, constraint_340_value);

    // bit is 0 or 1.
    let constraint_341_value =
        eval!(context, (carry_lo_bit_col363) * ((carry_lo_bit_col363) - (1)));
    acc.add_constraint(context, constraint_341_value);

    // bit is 0 or 1.
    let constraint_342_value =
        eval!(context, (carry_lo_bit_col364) * ((carry_lo_bit_col364) - (1)));
    acc.add_constraint(context, constraint_342_value);

    // sum low equation.
    let constraint_343_value = eval!(
        context,
        (((((((((((((((((((((((sha256_bit_col200)
            + ((sha256_bit_col201) * (2)))
            + ((sha256_bit_col202) * (4)))
            + ((sha256_bit_col203) * (8)))
            + ((sha256_bit_col204) * (16)))
            + ((sha256_bit_col205) * (32)))
            + ((sha256_bit_col206) * (64)))
            + ((sha256_bit_col207) * (128)))
            + ((sha256_bit_col208) * (256)))
            + ((sha256_bit_col209) * (512)))
            + ((sha256_bit_col210) * (1024)))
            + ((sha256_bit_col211) * (2048)))
            + ((sha256_bit_col212) * (4096)))
            + ((sha256_bit_col213) * (8192)))
            + ((sha256_bit_col214) * (16384)))
            + ((sha256_bit_col215) * (32768)))
            + ((((((((((((((((((((sum_bit_col238) + (sum_bit_col243))
                + (sum_bit_col260))
                - ((2)
                    * ((((sum_bit_col238) * (sum_bit_col243))
                        + ((sum_bit_col243) * (sum_bit_col260)))
                        + ((sum_bit_col260) * (sum_bit_col238)))))
                + ((((4) * (sum_bit_col238)) * (sum_bit_col243))
                    * (sum_bit_col260)))
                + ((((((sum_bit_col239) + (sum_bit_col244))
                    + (sum_bit_col261))
                    - ((2)
                        * ((((sum_bit_col239) * (sum_bit_col244))
                            + ((sum_bit_col244) * (sum_bit_col261)))
                            + ((sum_bit_col261) * (sum_bit_col239)))))
                    + ((((4) * (sum_bit_col239)) * (sum_bit_col244))
                        * (sum_bit_col261)))
                    * (2)))
                + ((((((sum_bit_col240) + (sum_bit_col245))
                    + (sum_bit_col262))
                    - ((2)
                        * ((((sum_bit_col240) * (sum_bit_col245))
                            + ((sum_bit_col245) * (sum_bit_col262)))
                            + ((sum_bit_col262) * (sum_bit_col240)))))
                    + ((((4) * (sum_bit_col240)) * (sum_bit_col245))
                        * (sum_bit_col262)))
                    * (4)))
                + ((((((sum_bit_col241) + (sum_bit_col246))
                    + (sum_bit_col263))
                    - ((2)
                        * ((((sum_bit_col241) * (sum_bit_col246))
                            + ((sum_bit_col246) * (sum_bit_col263)))
                            + ((sum_bit_col263) * (sum_bit_col241)))))
                    + ((((4) * (sum_bit_col241)) * (sum_bit_col246))
                        * (sum_bit_col263)))
                    * (8)))
                + ((((((sum_bit_col242) + (sum_bit_col247))
                    + (sum_bit_col264))
                    - ((2)
                        * ((((sum_bit_col242) * (sum_bit_col247))
                            + ((sum_bit_col247) * (sum_bit_col264)))
                            + ((sum_bit_col264) * (sum_bit_col242)))))
                    + ((((4) * (sum_bit_col242)) * (sum_bit_col247))
                        * (sum_bit_col264)))
                    * (16)))
                + ((((((sum_bit_col243) + (sum_bit_col251))
                    + (sum_bit_col265))
                    - ((2)
                        * ((((sum_bit_col243) * (sum_bit_col251))
                            + ((sum_bit_col251) * (sum_bit_col265)))
                            + ((sum_bit_col265) * (sum_bit_col243)))))
                    + ((((4) * (sum_bit_col243)) * (sum_bit_col251))
                        * (sum_bit_col265)))
                    * (32)))
                + ((((((sum_bit_col244) + (sum_bit_col252)) + (sum_bit_col266))
                    - ((2)
                        * ((((sum_bit_col244) * (sum_bit_col252))
                            + ((sum_bit_col252) * (sum_bit_col266)))
                            + ((sum_bit_col266) * (sum_bit_col244)))))
                    + ((((4) * (sum_bit_col244)) * (sum_bit_col252))
                        * (sum_bit_col266)))
                    * (64)))
                + ((((((sum_bit_col245) + (sum_bit_col253)) + (sum_bit_col232))
                    - ((2)
                        * ((((sum_bit_col245) * (sum_bit_col253))
                            + ((sum_bit_col253) * (sum_bit_col232)))
                            + ((sum_bit_col232) * (sum_bit_col245)))))
                    + ((((4) * (sum_bit_col245)) * (sum_bit_col253))
                        * (sum_bit_col232)))
                    * (128)))
                + ((((((sum_bit_col246) + (sum_bit_col254)) + (sum_bit_col233))
                    - ((2)
                        * ((((sum_bit_col246) * (sum_bit_col254))
                            + ((sum_bit_col254) * (sum_bit_col233)))
                            + ((sum_bit_col233) * (sum_bit_col246)))))
                    + ((((4) * (sum_bit_col246)) * (sum_bit_col254))
                        * (sum_bit_col233)))
                    * (256)))
                + ((((((sum_bit_col247) + (sum_bit_col255)) + (sum_bit_col234))
                    - ((2)
                        * ((((sum_bit_col247) * (sum_bit_col255))
                            + ((sum_bit_col255) * (sum_bit_col234)))
                            + ((sum_bit_col234) * (sum_bit_col247)))))
                    + ((((4) * (sum_bit_col247)) * (sum_bit_col255))
                        * (sum_bit_col234)))
                    * (512)))
                + ((((((sum_bit_col251) + (sum_bit_col256)) + (sum_bit_col235))
                    - ((2)
                        * ((((sum_bit_col251) * (sum_bit_col256))
                            + ((sum_bit_col256) * (sum_bit_col235)))
                            + ((sum_bit_col235) * (sum_bit_col251)))))
                    + ((((4) * (sum_bit_col251)) * (sum_bit_col256))
                        * (sum_bit_col235)))
                    * (1024)))
                + ((((((sum_bit_col252) + (sum_bit_col257)) + (sum_bit_col236))
                    - ((2)
                        * ((((sum_bit_col252) * (sum_bit_col257))
                            + ((sum_bit_col257) * (sum_bit_col236)))
                            + ((sum_bit_col236) * (sum_bit_col252)))))
                    + ((((4) * (sum_bit_col252)) * (sum_bit_col257))
                        * (sum_bit_col236)))
                    * (2048)))
                + ((((((sum_bit_col253) + (sum_bit_col258)) + (sum_bit_col237))
                    - ((2)
                        * ((((sum_bit_col253) * (sum_bit_col258))
                            + ((sum_bit_col258) * (sum_bit_col237)))
                            + ((sum_bit_col237) * (sum_bit_col253)))))
                    + ((((4) * (sum_bit_col253)) * (sum_bit_col258))
                        * (sum_bit_col237)))
                    * (4096)))
                + ((((((sum_bit_col254) + (sum_bit_col259)) + (sum_bit_col238))
                    - ((2)
                        * ((((sum_bit_col254) * (sum_bit_col259))
                            + ((sum_bit_col259) * (sum_bit_col238)))
                            + ((sum_bit_col238) * (sum_bit_col254)))))
                    + ((((4) * (sum_bit_col254)) * (sum_bit_col259))
                        * (sum_bit_col238)))
                    * (8192)))
                + ((((((sum_bit_col255) + (sum_bit_col260)) + (sum_bit_col239))
                    - ((2)
                        * ((((sum_bit_col255) * (sum_bit_col260))
                            + ((sum_bit_col260) * (sum_bit_col239)))
                            + ((sum_bit_col239) * (sum_bit_col255)))))
                    + ((((4) * (sum_bit_col255)) * (sum_bit_col260)) * (sum_bit_col239)))
                    * (16384)))
                + ((((((sum_bit_col256) + (sum_bit_col261)) + (sum_bit_col240))
                    - ((2)
                        * ((((sum_bit_col256) * (sum_bit_col261))
                            + ((sum_bit_col261) * (sum_bit_col240)))
                            + ((sum_bit_col240) * (sum_bit_col256)))))
                    + ((((4) * (sum_bit_col256)) * (sum_bit_col261)) * (sum_bit_col240)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col168)
                + ((sum_bit_col232)
                    * ((sha256_bit_col136) - (sha256_bit_col168))))
                + (((sha256_bit_col169)
                    + ((sum_bit_col233)
                        * ((sha256_bit_col137) - (sha256_bit_col169))))
                    * (2)))
                + (((sha256_bit_col170)
                    + ((sum_bit_col234)
                        * ((sha256_bit_col138) - (sha256_bit_col170))))
                    * (4)))
                + (((sha256_bit_col171)
                    + ((sum_bit_col235)
                        * ((sha256_bit_col139) - (sha256_bit_col171))))
                    * (8)))
                + (((sha256_bit_col172)
                    + ((sum_bit_col236)
                        * ((sha256_bit_col140) - (sha256_bit_col172))))
                    * (16)))
                + (((sha256_bit_col173)
                    + ((sum_bit_col237)
                        * ((sha256_bit_col141) - (sha256_bit_col173))))
                    * (32)))
                + (((sha256_bit_col174)
                    + ((sum_bit_col238)
                        * ((sha256_bit_col142) - (sha256_bit_col174))))
                    * (64)))
                + (((sha256_bit_col175)
                    + ((sum_bit_col239)
                        * ((sha256_bit_col143) - (sha256_bit_col175))))
                    * (128)))
                + (((sha256_bit_col176)
                    + ((sum_bit_col240)
                        * ((sha256_bit_col144) - (sha256_bit_col176))))
                    * (256)))
                + (((sha256_bit_col177)
                    + ((sum_bit_col241)
                        * ((sha256_bit_col145) - (sha256_bit_col177))))
                    * (512)))
                + (((sha256_bit_col178)
                    + ((sum_bit_col242)
                        * ((sha256_bit_col146) - (sha256_bit_col178))))
                    * (1024)))
                + (((sha256_bit_col179)
                    + ((sum_bit_col243) * ((sha256_bit_col147) - (sha256_bit_col179))))
                    * (2048)))
                + (((sha256_bit_col180)
                    + ((sum_bit_col244) * ((sha256_bit_col148) - (sha256_bit_col180))))
                    * (4096)))
                + (((sha256_bit_col181)
                    + ((sum_bit_col245) * ((sha256_bit_col149) - (sha256_bit_col181))))
                    * (8192)))
                + (((sha256_bit_col182)
                    + ((sum_bit_col246) * ((sha256_bit_col150) - (sha256_bit_col182))))
                    * (16384)))
                + (((sha256_bit_col183)
                    + ((sum_bit_col247) * ((sha256_bit_col151) - (sha256_bit_col183))))
                    * (32768))))
            + (sha256_rounds_k_lo_1))
            + (input_w_1_limb_0_col18))
            + ((((((((((((((((((((sum_bit_col272) + (sum_bit_col283))
                + (sum_bit_col295))
                - ((2)
                    * ((((sum_bit_col272) * (sum_bit_col283))
                        + ((sum_bit_col283) * (sum_bit_col295)))
                        + ((sum_bit_col295) * (sum_bit_col272)))))
                + ((((4) * (sum_bit_col272)) * (sum_bit_col283))
                    * (sum_bit_col295)))
                + ((((((sum_bit_col273) + (sum_bit_col284))
                    + (sum_bit_col296))
                    - ((2)
                        * ((((sum_bit_col273) * (sum_bit_col284))
                            + ((sum_bit_col284) * (sum_bit_col296)))
                            + ((sum_bit_col296) * (sum_bit_col273)))))
                    + ((((4) * (sum_bit_col273)) * (sum_bit_col284))
                        * (sum_bit_col296)))
                    * (2)))
                + ((((((sum_bit_col274) + (sum_bit_col285)) + (sum_bit_col297))
                    - ((2)
                        * ((((sum_bit_col274) * (sum_bit_col285))
                            + ((sum_bit_col285) * (sum_bit_col297)))
                            + ((sum_bit_col297) * (sum_bit_col274)))))
                    + ((((4) * (sum_bit_col274)) * (sum_bit_col285))
                        * (sum_bit_col297)))
                    * (4)))
                + ((((((sum_bit_col275) + (sum_bit_col289)) + (sum_bit_col298))
                    - ((2)
                        * ((((sum_bit_col275) * (sum_bit_col289))
                            + ((sum_bit_col289) * (sum_bit_col298)))
                            + ((sum_bit_col298) * (sum_bit_col275)))))
                    + ((((4) * (sum_bit_col275)) * (sum_bit_col289))
                        * (sum_bit_col298)))
                    * (8)))
                + ((((((sum_bit_col276) + (sum_bit_col290)) + (sum_bit_col299))
                    - ((2)
                        * ((((sum_bit_col276) * (sum_bit_col290))
                            + ((sum_bit_col290) * (sum_bit_col299)))
                            + ((sum_bit_col299) * (sum_bit_col276)))))
                    + ((((4) * (sum_bit_col276)) * (sum_bit_col290))
                        * (sum_bit_col299)))
                    * (16)))
                + ((((((sum_bit_col277) + (sum_bit_col291)) + (sum_bit_col300))
                    - ((2)
                        * ((((sum_bit_col277) * (sum_bit_col291))
                            + ((sum_bit_col291) * (sum_bit_col300)))
                            + ((sum_bit_col300) * (sum_bit_col277)))))
                    + ((((4) * (sum_bit_col277)) * (sum_bit_col291))
                        * (sum_bit_col300)))
                    * (32)))
                + ((((((sum_bit_col278) + (sum_bit_col292)) + (sum_bit_col301))
                    - ((2)
                        * ((((sum_bit_col278) * (sum_bit_col292))
                            + ((sum_bit_col292) * (sum_bit_col301)))
                            + ((sum_bit_col301) * (sum_bit_col278)))))
                    + ((((4) * (sum_bit_col278)) * (sum_bit_col292))
                        * (sum_bit_col301)))
                    * (64)))
                + ((((((sum_bit_col279) + (sum_bit_col293)) + (sum_bit_col302))
                    - ((2)
                        * ((((sum_bit_col279) * (sum_bit_col293))
                            + ((sum_bit_col293) * (sum_bit_col302)))
                            + ((sum_bit_col302) * (sum_bit_col279)))))
                    + ((((4) * (sum_bit_col279)) * (sum_bit_col293))
                        * (sum_bit_col302)))
                    * (128)))
                + ((((((sum_bit_col280) + (sum_bit_col294)) + (sum_bit_col303))
                    - ((2)
                        * ((((sum_bit_col280) * (sum_bit_col294))
                            + ((sum_bit_col294) * (sum_bit_col303)))
                            + ((sum_bit_col303) * (sum_bit_col280)))))
                    + ((((4) * (sum_bit_col280)) * (sum_bit_col294))
                        * (sum_bit_col303)))
                    * (256)))
                + ((((((sum_bit_col281) + (sum_bit_col295)) + (sum_bit_col304))
                    - ((2)
                        * ((((sum_bit_col281) * (sum_bit_col295))
                            + ((sum_bit_col295) * (sum_bit_col304)))
                            + ((sum_bit_col304) * (sum_bit_col281)))))
                    + ((((4) * (sum_bit_col281)) * (sum_bit_col295))
                        * (sum_bit_col304)))
                    * (512)))
                + ((((((sum_bit_col282) + (sum_bit_col296)) + (sum_bit_col270))
                    - ((2)
                        * ((((sum_bit_col282) * (sum_bit_col296))
                            + ((sum_bit_col296) * (sum_bit_col270)))
                            + ((sum_bit_col270) * (sum_bit_col282)))))
                    + ((((4) * (sum_bit_col282)) * (sum_bit_col296)) * (sum_bit_col270)))
                    * (1024)))
                + ((((((sum_bit_col283) + (sum_bit_col297)) + (sum_bit_col271))
                    - ((2)
                        * ((((sum_bit_col283) * (sum_bit_col297))
                            + ((sum_bit_col297) * (sum_bit_col271)))
                            + ((sum_bit_col271) * (sum_bit_col283)))))
                    + ((((4) * (sum_bit_col283)) * (sum_bit_col297)) * (sum_bit_col271)))
                    * (2048)))
                + ((((((sum_bit_col284) + (sum_bit_col298)) + (sum_bit_col272))
                    - ((2)
                        * ((((sum_bit_col284) * (sum_bit_col298))
                            + ((sum_bit_col298) * (sum_bit_col272)))
                            + ((sum_bit_col272) * (sum_bit_col284)))))
                    + ((((4) * (sum_bit_col284)) * (sum_bit_col298)) * (sum_bit_col272)))
                    * (4096)))
                + ((((((sum_bit_col285) + (sum_bit_col299)) + (sum_bit_col273))
                    - ((2)
                        * ((((sum_bit_col285) * (sum_bit_col299))
                            + ((sum_bit_col299) * (sum_bit_col273)))
                            + ((sum_bit_col273) * (sum_bit_col285)))))
                    + ((((4) * (sum_bit_col285)) * (sum_bit_col299)) * (sum_bit_col273)))
                    * (8192)))
                + ((((((sum_bit_col289) + (sum_bit_col300)) + (sum_bit_col274))
                    - ((2)
                        * ((((sum_bit_col289) * (sum_bit_col300))
                            + ((sum_bit_col300) * (sum_bit_col274)))
                            + ((sum_bit_col274) * (sum_bit_col289)))))
                    + ((((4) * (sum_bit_col289)) * (sum_bit_col300)) * (sum_bit_col274)))
                    * (16384)))
                + ((((((sum_bit_col290) + (sum_bit_col301)) + (sum_bit_col275))
                    - ((2)
                        * ((((sum_bit_col290) * (sum_bit_col301))
                            + ((sum_bit_col301) * (sum_bit_col275)))
                            + ((sum_bit_col275) * (sum_bit_col290)))))
                    + ((((4) * (sum_bit_col290)) * (sum_bit_col301)) * (sum_bit_col275)))
                    * (32768))))
            + ((((((((((((((((((((sum_bit_col270) * (sha256_bit_col40))
                + ((sha256_bit_col40) * (sha256_bit_col72)))
                + ((sha256_bit_col72) * (sum_bit_col270)))
                - ((((2) * (sum_bit_col270)) * (sha256_bit_col40))
                    * (sha256_bit_col72)))
                + ((((((sum_bit_col271) * (sha256_bit_col41))
                    + ((sha256_bit_col41) * (sha256_bit_col73)))
                    + ((sha256_bit_col73) * (sum_bit_col271)))
                    - ((((2) * (sum_bit_col271)) * (sha256_bit_col41))
                        * (sha256_bit_col73)))
                    * (2)))
                + ((((((sum_bit_col272) * (sha256_bit_col42))
                    + ((sha256_bit_col42) * (sha256_bit_col74)))
                    + ((sha256_bit_col74) * (sum_bit_col272)))
                    - ((((2) * (sum_bit_col272)) * (sha256_bit_col42))
                        * (sha256_bit_col74)))
                    * (4)))
                + ((((((sum_bit_col273) * (sha256_bit_col43))
                    + ((sha256_bit_col43) * (sha256_bit_col75)))
                    + ((sha256_bit_col75) * (sum_bit_col273)))
                    - ((((2) * (sum_bit_col273)) * (sha256_bit_col43))
                        * (sha256_bit_col75)))
                    * (8)))
                + ((((((sum_bit_col274) * (sha256_bit_col44))
                    + ((sha256_bit_col44) * (sha256_bit_col76)))
                    + ((sha256_bit_col76) * (sum_bit_col274)))
                    - ((((2) * (sum_bit_col274)) * (sha256_bit_col44))
                        * (sha256_bit_col76)))
                    * (16)))
                + ((((((sum_bit_col275) * (sha256_bit_col45))
                    + ((sha256_bit_col45) * (sha256_bit_col77)))
                    + ((sha256_bit_col77) * (sum_bit_col275)))
                    - ((((2) * (sum_bit_col275)) * (sha256_bit_col45))
                        * (sha256_bit_col77)))
                    * (32)))
                + ((((((sum_bit_col276) * (sha256_bit_col46))
                    + ((sha256_bit_col46) * (sha256_bit_col78)))
                    + ((sha256_bit_col78) * (sum_bit_col276)))
                    - ((((2) * (sum_bit_col276)) * (sha256_bit_col46))
                        * (sha256_bit_col78)))
                    * (64)))
                + ((((((sum_bit_col277) * (sha256_bit_col47))
                    + ((sha256_bit_col47) * (sha256_bit_col79)))
                    + ((sha256_bit_col79) * (sum_bit_col277)))
                    - ((((2) * (sum_bit_col277)) * (sha256_bit_col47))
                        * (sha256_bit_col79)))
                    * (128)))
                + ((((((sum_bit_col278) * (sha256_bit_col48))
                    + ((sha256_bit_col48) * (sha256_bit_col80)))
                    + ((sha256_bit_col80) * (sum_bit_col278)))
                    - ((((2) * (sum_bit_col278)) * (sha256_bit_col48))
                        * (sha256_bit_col80)))
                    * (256)))
                + ((((((sum_bit_col279) * (sha256_bit_col49))
                    + ((sha256_bit_col49) * (sha256_bit_col81)))
                    + ((sha256_bit_col81) * (sum_bit_col279)))
                    - ((((2) * (sum_bit_col279)) * (sha256_bit_col49))
                        * (sha256_bit_col81)))
                    * (512)))
                + ((((((sum_bit_col280) * (sha256_bit_col50))
                    + ((sha256_bit_col50) * (sha256_bit_col82)))
                    + ((sha256_bit_col82) * (sum_bit_col280)))
                    - ((((2) * (sum_bit_col280)) * (sha256_bit_col50))
                        * (sha256_bit_col82)))
                    * (1024)))
                + ((((((sum_bit_col281) * (sha256_bit_col51))
                    + ((sha256_bit_col51) * (sha256_bit_col83)))
                    + ((sha256_bit_col83) * (sum_bit_col281)))
                    - ((((2) * (sum_bit_col281)) * (sha256_bit_col51))
                        * (sha256_bit_col83)))
                    * (2048)))
                + ((((((sum_bit_col282) * (sha256_bit_col52))
                    + ((sha256_bit_col52) * (sha256_bit_col84)))
                    + ((sha256_bit_col84) * (sum_bit_col282)))
                    - ((((2) * (sum_bit_col282)) * (sha256_bit_col52))
                        * (sha256_bit_col84)))
                    * (4096)))
                + ((((((sum_bit_col283) * (sha256_bit_col53))
                    + ((sha256_bit_col53) * (sha256_bit_col85)))
                    + ((sha256_bit_col85) * (sum_bit_col283)))
                    - ((((2) * (sum_bit_col283)) * (sha256_bit_col53)) * (sha256_bit_col85)))
                    * (8192)))
                + ((((((sum_bit_col284) * (sha256_bit_col54))
                    + ((sha256_bit_col54) * (sha256_bit_col86)))
                    + ((sha256_bit_col86) * (sum_bit_col284)))
                    - ((((2) * (sum_bit_col284)) * (sha256_bit_col54)) * (sha256_bit_col86)))
                    * (16384)))
                + ((((((sum_bit_col285) * (sha256_bit_col55))
                    + ((sha256_bit_col55) * (sha256_bit_col87)))
                    + ((sha256_bit_col87) * (sum_bit_col285)))
                    - ((((2) * (sum_bit_col285)) * (sha256_bit_col55)) * (sha256_bit_col87)))
                    * (32768))))
            - ((((((((((((((((sum_bit_col346) + ((sum_bit_col347) * (2)))
                + ((sum_bit_col348) * (4)))
                + ((sum_bit_col349) * (8)))
                + ((sum_bit_col350) * (16)))
                + ((sum_bit_col351) * (32)))
                + ((sum_bit_col352) * (64)))
                + ((sum_bit_col353) * (128)))
                + ((sum_bit_col354) * (256)))
                + ((sum_bit_col355) * (512)))
                + ((sum_bit_col356) * (1024)))
                + ((sum_bit_col357) * (2048)))
                + ((sum_bit_col358) * (4096)))
                + ((sum_bit_col359) * (8192)))
                + ((sum_bit_col360) * (16384)))
                + ((sum_bit_col361) * (32768))))
            - ((65536)
                * (((carry_lo_bit_col362) + ((carry_lo_bit_col363) * (2)))
                    + ((carry_lo_bit_col364) * (4))))
    );
    acc.add_constraint(context, constraint_343_value);

    // bit is 0 or 1.
    let constraint_344_value = eval!(context, (sum_bit_col365) * ((sum_bit_col365) - (1)));
    acc.add_constraint(context, constraint_344_value);

    // bit is 0 or 1.
    let constraint_345_value = eval!(context, (sum_bit_col366) * ((sum_bit_col366) - (1)));
    acc.add_constraint(context, constraint_345_value);

    // bit is 0 or 1.
    let constraint_346_value = eval!(context, (sum_bit_col367) * ((sum_bit_col367) - (1)));
    acc.add_constraint(context, constraint_346_value);

    // bit is 0 or 1.
    let constraint_347_value = eval!(context, (sum_bit_col368) * ((sum_bit_col368) - (1)));
    acc.add_constraint(context, constraint_347_value);

    // bit is 0 or 1.
    let constraint_348_value = eval!(context, (sum_bit_col369) * ((sum_bit_col369) - (1)));
    acc.add_constraint(context, constraint_348_value);

    // bit is 0 or 1.
    let constraint_349_value = eval!(context, (sum_bit_col370) * ((sum_bit_col370) - (1)));
    acc.add_constraint(context, constraint_349_value);

    // bit is 0 or 1.
    let constraint_350_value = eval!(context, (sum_bit_col371) * ((sum_bit_col371) - (1)));
    acc.add_constraint(context, constraint_350_value);

    // bit is 0 or 1.
    let constraint_351_value = eval!(context, (sum_bit_col372) * ((sum_bit_col372) - (1)));
    acc.add_constraint(context, constraint_351_value);

    // bit is 0 or 1.
    let constraint_352_value = eval!(context, (sum_bit_col373) * ((sum_bit_col373) - (1)));
    acc.add_constraint(context, constraint_352_value);

    // bit is 0 or 1.
    let constraint_353_value = eval!(context, (sum_bit_col374) * ((sum_bit_col374) - (1)));
    acc.add_constraint(context, constraint_353_value);

    // bit is 0 or 1.
    let constraint_354_value = eval!(context, (sum_bit_col375) * ((sum_bit_col375) - (1)));
    acc.add_constraint(context, constraint_354_value);

    // bit is 0 or 1.
    let constraint_355_value = eval!(context, (sum_bit_col376) * ((sum_bit_col376) - (1)));
    acc.add_constraint(context, constraint_355_value);

    // bit is 0 or 1.
    let constraint_356_value = eval!(context, (sum_bit_col377) * ((sum_bit_col377) - (1)));
    acc.add_constraint(context, constraint_356_value);

    // bit is 0 or 1.
    let constraint_357_value = eval!(context, (sum_bit_col378) * ((sum_bit_col378) - (1)));
    acc.add_constraint(context, constraint_357_value);

    // bit is 0 or 1.
    let constraint_358_value = eval!(context, (sum_bit_col379) * ((sum_bit_col379) - (1)));
    acc.add_constraint(context, constraint_358_value);

    // bit is 0 or 1.
    let constraint_359_value = eval!(context, (sum_bit_col380) * ((sum_bit_col380) - (1)));
    acc.add_constraint(context, constraint_359_value);

    // bit is 0 or 1.
    let constraint_360_value =
        eval!(context, (carry_hi_bit_col381) * ((carry_hi_bit_col381) - (1)));
    acc.add_constraint(context, constraint_360_value);

    // bit is 0 or 1.
    let constraint_361_value =
        eval!(context, (carry_hi_bit_col382) * ((carry_hi_bit_col382) - (1)));
    acc.add_constraint(context, constraint_361_value);

    // bit is 0 or 1.
    let constraint_362_value =
        eval!(context, (carry_hi_bit_col383) * ((carry_hi_bit_col383) - (1)));
    acc.add_constraint(context, constraint_362_value);

    // sum high equation.
    let constraint_363_value = eval!(
        context,
        ((((((((((((((((((((((((sha256_bit_col216)
            + ((sha256_bit_col217) * (2)))
            + ((sha256_bit_col218) * (4)))
            + ((sha256_bit_col219) * (8)))
            + ((sha256_bit_col220) * (16)))
            + ((sha256_bit_col221) * (32)))
            + ((sha256_bit_col222) * (64)))
            + ((sha256_bit_col223) * (128)))
            + ((sha256_bit_col224) * (256)))
            + ((sha256_bit_col225) * (512)))
            + ((sha256_bit_col226) * (1024)))
            + ((sha256_bit_col227) * (2048)))
            + ((sha256_bit_col228) * (4096)))
            + ((sha256_bit_col229) * (8192)))
            + ((sha256_bit_col230) * (16384)))
            + ((sha256_bit_col231) * (32768)))
            + ((((((((((((((((((((sum_bit_col257) + (sum_bit_col262))
                + (sum_bit_col241))
                - ((2)
                    * ((((sum_bit_col257) * (sum_bit_col262))
                        + ((sum_bit_col262) * (sum_bit_col241)))
                        + ((sum_bit_col241) * (sum_bit_col257)))))
                + ((((4) * (sum_bit_col257)) * (sum_bit_col262))
                    * (sum_bit_col241)))
                + ((((((sum_bit_col258) + (sum_bit_col263))
                    + (sum_bit_col242))
                    - ((2)
                        * ((((sum_bit_col258) * (sum_bit_col263))
                            + ((sum_bit_col263) * (sum_bit_col242)))
                            + ((sum_bit_col242) * (sum_bit_col258)))))
                    + ((((4) * (sum_bit_col258)) * (sum_bit_col263))
                        * (sum_bit_col242)))
                    * (2)))
                + ((((((sum_bit_col259) + (sum_bit_col264))
                    + (sum_bit_col243))
                    - ((2)
                        * ((((sum_bit_col259) * (sum_bit_col264))
                            + ((sum_bit_col264) * (sum_bit_col243)))
                            + ((sum_bit_col243) * (sum_bit_col259)))))
                    + ((((4) * (sum_bit_col259)) * (sum_bit_col264))
                        * (sum_bit_col243)))
                    * (4)))
                + ((((((sum_bit_col260) + (sum_bit_col265))
                    + (sum_bit_col244))
                    - ((2)
                        * ((((sum_bit_col260) * (sum_bit_col265))
                            + ((sum_bit_col265) * (sum_bit_col244)))
                            + ((sum_bit_col244) * (sum_bit_col260)))))
                    + ((((4) * (sum_bit_col260)) * (sum_bit_col265))
                        * (sum_bit_col244)))
                    * (8)))
                + ((((((sum_bit_col261) + (sum_bit_col266))
                    + (sum_bit_col245))
                    - ((2)
                        * ((((sum_bit_col261) * (sum_bit_col266))
                            + ((sum_bit_col266) * (sum_bit_col245)))
                            + ((sum_bit_col245) * (sum_bit_col261)))))
                    + ((((4) * (sum_bit_col261)) * (sum_bit_col266))
                        * (sum_bit_col245)))
                    * (16)))
                + ((((((sum_bit_col262) + (sum_bit_col232))
                    + (sum_bit_col246))
                    - ((2)
                        * ((((sum_bit_col262) * (sum_bit_col232))
                            + ((sum_bit_col232) * (sum_bit_col246)))
                            + ((sum_bit_col246) * (sum_bit_col262)))))
                    + ((((4) * (sum_bit_col262)) * (sum_bit_col232))
                        * (sum_bit_col246)))
                    * (32)))
                + ((((((sum_bit_col263) + (sum_bit_col233))
                    + (sum_bit_col247))
                    - ((2)
                        * ((((sum_bit_col263) * (sum_bit_col233))
                            + ((sum_bit_col233) * (sum_bit_col247)))
                            + ((sum_bit_col247) * (sum_bit_col263)))))
                    + ((((4) * (sum_bit_col263)) * (sum_bit_col233))
                        * (sum_bit_col247)))
                    * (64)))
                + ((((((sum_bit_col264) + (sum_bit_col234)) + (sum_bit_col251))
                    - ((2)
                        * ((((sum_bit_col264) * (sum_bit_col234))
                            + ((sum_bit_col234) * (sum_bit_col251)))
                            + ((sum_bit_col251) * (sum_bit_col264)))))
                    + ((((4) * (sum_bit_col264)) * (sum_bit_col234))
                        * (sum_bit_col251)))
                    * (128)))
                + ((((((sum_bit_col265) + (sum_bit_col235)) + (sum_bit_col252))
                    - ((2)
                        * ((((sum_bit_col265) * (sum_bit_col235))
                            + ((sum_bit_col235) * (sum_bit_col252)))
                            + ((sum_bit_col252) * (sum_bit_col265)))))
                    + ((((4) * (sum_bit_col265)) * (sum_bit_col235))
                        * (sum_bit_col252)))
                    * (256)))
                + ((((((sum_bit_col266) + (sum_bit_col236)) + (sum_bit_col253))
                    - ((2)
                        * ((((sum_bit_col266) * (sum_bit_col236))
                            + ((sum_bit_col236) * (sum_bit_col253)))
                            + ((sum_bit_col253) * (sum_bit_col266)))))
                    + ((((4) * (sum_bit_col266)) * (sum_bit_col236))
                        * (sum_bit_col253)))
                    * (512)))
                + ((((((sum_bit_col232) + (sum_bit_col237)) + (sum_bit_col254))
                    - ((2)
                        * ((((sum_bit_col232) * (sum_bit_col237))
                            + ((sum_bit_col237) * (sum_bit_col254)))
                            + ((sum_bit_col254) * (sum_bit_col232)))))
                    + ((((4) * (sum_bit_col232)) * (sum_bit_col237))
                        * (sum_bit_col254)))
                    * (1024)))
                + ((((((sum_bit_col233) + (sum_bit_col238)) + (sum_bit_col255))
                    - ((2)
                        * ((((sum_bit_col233) * (sum_bit_col238))
                            + ((sum_bit_col238) * (sum_bit_col255)))
                            + ((sum_bit_col255) * (sum_bit_col233)))))
                    + ((((4) * (sum_bit_col233)) * (sum_bit_col238))
                        * (sum_bit_col255)))
                    * (2048)))
                + ((((((sum_bit_col234) + (sum_bit_col239)) + (sum_bit_col256))
                    - ((2)
                        * ((((sum_bit_col234) * (sum_bit_col239))
                            + ((sum_bit_col239) * (sum_bit_col256)))
                            + ((sum_bit_col256) * (sum_bit_col234)))))
                    + ((((4) * (sum_bit_col234)) * (sum_bit_col239))
                        * (sum_bit_col256)))
                    * (4096)))
                + ((((((sum_bit_col235) + (sum_bit_col240)) + (sum_bit_col257))
                    - ((2)
                        * ((((sum_bit_col235) * (sum_bit_col240))
                            + ((sum_bit_col240) * (sum_bit_col257)))
                            + ((sum_bit_col257) * (sum_bit_col235)))))
                    + ((((4) * (sum_bit_col235)) * (sum_bit_col240))
                        * (sum_bit_col257)))
                    * (8192)))
                + ((((((sum_bit_col236) + (sum_bit_col241)) + (sum_bit_col258))
                    - ((2)
                        * ((((sum_bit_col236) * (sum_bit_col241))
                            + ((sum_bit_col241) * (sum_bit_col258)))
                            + ((sum_bit_col258) * (sum_bit_col236)))))
                    + ((((4) * (sum_bit_col236)) * (sum_bit_col241))
                        * (sum_bit_col258)))
                    * (16384)))
                + ((((((sum_bit_col237) + (sum_bit_col242)) + (sum_bit_col259))
                    - ((2)
                        * ((((sum_bit_col237) * (sum_bit_col242))
                            + ((sum_bit_col242) * (sum_bit_col259)))
                            + ((sum_bit_col259) * (sum_bit_col237)))))
                    + ((((4) * (sum_bit_col237)) * (sum_bit_col242)) * (sum_bit_col259)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col184)
                + ((sum_bit_col251)
                    * ((sha256_bit_col152) - (sha256_bit_col184))))
                + (((sha256_bit_col185)
                    + ((sum_bit_col252)
                        * ((sha256_bit_col153) - (sha256_bit_col185))))
                    * (2)))
                + (((sha256_bit_col186)
                    + ((sum_bit_col253)
                        * ((sha256_bit_col154) - (sha256_bit_col186))))
                    * (4)))
                + (((sha256_bit_col187)
                    + ((sum_bit_col254)
                        * ((sha256_bit_col155) - (sha256_bit_col187))))
                    * (8)))
                + (((sha256_bit_col188)
                    + ((sum_bit_col255)
                        * ((sha256_bit_col156) - (sha256_bit_col188))))
                    * (16)))
                + (((sha256_bit_col189)
                    + ((sum_bit_col256)
                        * ((sha256_bit_col157) - (sha256_bit_col189))))
                    * (32)))
                + (((sha256_bit_col190)
                    + ((sum_bit_col257)
                        * ((sha256_bit_col158) - (sha256_bit_col190))))
                    * (64)))
                + (((sha256_bit_col191)
                    + ((sum_bit_col258)
                        * ((sha256_bit_col159) - (sha256_bit_col191))))
                    * (128)))
                + (((sha256_bit_col192)
                    + ((sum_bit_col259)
                        * ((sha256_bit_col160) - (sha256_bit_col192))))
                    * (256)))
                + (((sha256_bit_col193)
                    + ((sum_bit_col260)
                        * ((sha256_bit_col161) - (sha256_bit_col193))))
                    * (512)))
                + (((sha256_bit_col194)
                    + ((sum_bit_col261)
                        * ((sha256_bit_col162) - (sha256_bit_col194))))
                    * (1024)))
                + (((sha256_bit_col195)
                    + ((sum_bit_col262)
                        * ((sha256_bit_col163) - (sha256_bit_col195))))
                    * (2048)))
                + (((sha256_bit_col196)
                    + ((sum_bit_col263) * ((sha256_bit_col164) - (sha256_bit_col196))))
                    * (4096)))
                + (((sha256_bit_col197)
                    + ((sum_bit_col264) * ((sha256_bit_col165) - (sha256_bit_col197))))
                    * (8192)))
                + (((sha256_bit_col198)
                    + ((sum_bit_col265) * ((sha256_bit_col166) - (sha256_bit_col198))))
                    * (16384)))
                + (((sha256_bit_col199)
                    + ((sum_bit_col266) * ((sha256_bit_col167) - (sha256_bit_col199))))
                    * (32768))))
            + (sha256_rounds_k_hi_1))
            + (input_w_1_limb_1_col19))
            + ((((((((((((((((((((sum_bit_col291) + (sum_bit_col302))
                + (sum_bit_col276))
                - ((2)
                    * ((((sum_bit_col291) * (sum_bit_col302))
                        + ((sum_bit_col302) * (sum_bit_col276)))
                        + ((sum_bit_col276) * (sum_bit_col291)))))
                + ((((4) * (sum_bit_col291)) * (sum_bit_col302))
                    * (sum_bit_col276)))
                + ((((((sum_bit_col292) + (sum_bit_col303))
                    + (sum_bit_col277))
                    - ((2)
                        * ((((sum_bit_col292) * (sum_bit_col303))
                            + ((sum_bit_col303) * (sum_bit_col277)))
                            + ((sum_bit_col277) * (sum_bit_col292)))))
                    + ((((4) * (sum_bit_col292)) * (sum_bit_col303))
                        * (sum_bit_col277)))
                    * (2)))
                + ((((((sum_bit_col293) + (sum_bit_col304))
                    + (sum_bit_col278))
                    - ((2)
                        * ((((sum_bit_col293) * (sum_bit_col304))
                            + ((sum_bit_col304) * (sum_bit_col278)))
                            + ((sum_bit_col278) * (sum_bit_col293)))))
                    + ((((4) * (sum_bit_col293)) * (sum_bit_col304))
                        * (sum_bit_col278)))
                    * (4)))
                + ((((((sum_bit_col294) + (sum_bit_col270)) + (sum_bit_col279))
                    - ((2)
                        * ((((sum_bit_col294) * (sum_bit_col270))
                            + ((sum_bit_col270) * (sum_bit_col279)))
                            + ((sum_bit_col279) * (sum_bit_col294)))))
                    + ((((4) * (sum_bit_col294)) * (sum_bit_col270))
                        * (sum_bit_col279)))
                    * (8)))
                + ((((((sum_bit_col295) + (sum_bit_col271)) + (sum_bit_col280))
                    - ((2)
                        * ((((sum_bit_col295) * (sum_bit_col271))
                            + ((sum_bit_col271) * (sum_bit_col280)))
                            + ((sum_bit_col280) * (sum_bit_col295)))))
                    + ((((4) * (sum_bit_col295)) * (sum_bit_col271))
                        * (sum_bit_col280)))
                    * (16)))
                + ((((((sum_bit_col296) + (sum_bit_col272)) + (sum_bit_col281))
                    - ((2)
                        * ((((sum_bit_col296) * (sum_bit_col272))
                            + ((sum_bit_col272) * (sum_bit_col281)))
                            + ((sum_bit_col281) * (sum_bit_col296)))))
                    + ((((4) * (sum_bit_col296)) * (sum_bit_col272))
                        * (sum_bit_col281)))
                    * (32)))
                + ((((((sum_bit_col297) + (sum_bit_col273)) + (sum_bit_col282))
                    - ((2)
                        * ((((sum_bit_col297) * (sum_bit_col273))
                            + ((sum_bit_col273) * (sum_bit_col282)))
                            + ((sum_bit_col282) * (sum_bit_col297)))))
                    + ((((4) * (sum_bit_col297)) * (sum_bit_col273))
                        * (sum_bit_col282)))
                    * (64)))
                + ((((((sum_bit_col298) + (sum_bit_col274)) + (sum_bit_col283))
                    - ((2)
                        * ((((sum_bit_col298) * (sum_bit_col274))
                            + ((sum_bit_col274) * (sum_bit_col283)))
                            + ((sum_bit_col283) * (sum_bit_col298)))))
                    + ((((4) * (sum_bit_col298)) * (sum_bit_col274))
                        * (sum_bit_col283)))
                    * (128)))
                + ((((((sum_bit_col299) + (sum_bit_col275)) + (sum_bit_col284))
                    - ((2)
                        * ((((sum_bit_col299) * (sum_bit_col275))
                            + ((sum_bit_col275) * (sum_bit_col284)))
                            + ((sum_bit_col284) * (sum_bit_col299)))))
                    + ((((4) * (sum_bit_col299)) * (sum_bit_col275))
                        * (sum_bit_col284)))
                    * (256)))
                + ((((((sum_bit_col300) + (sum_bit_col276)) + (sum_bit_col285))
                    - ((2)
                        * ((((sum_bit_col300) * (sum_bit_col276))
                            + ((sum_bit_col276) * (sum_bit_col285)))
                            + ((sum_bit_col285) * (sum_bit_col300)))))
                    + ((((4) * (sum_bit_col300)) * (sum_bit_col276))
                        * (sum_bit_col285)))
                    * (512)))
                + ((((((sum_bit_col301) + (sum_bit_col277)) + (sum_bit_col289))
                    - ((2)
                        * ((((sum_bit_col301) * (sum_bit_col277))
                            + ((sum_bit_col277) * (sum_bit_col289)))
                            + ((sum_bit_col289) * (sum_bit_col301)))))
                    + ((((4) * (sum_bit_col301)) * (sum_bit_col277))
                        * (sum_bit_col289)))
                    * (1024)))
                + ((((((sum_bit_col302) + (sum_bit_col278)) + (sum_bit_col290))
                    - ((2)
                        * ((((sum_bit_col302) * (sum_bit_col278))
                            + ((sum_bit_col278) * (sum_bit_col290)))
                            + ((sum_bit_col290) * (sum_bit_col302)))))
                    + ((((4) * (sum_bit_col302)) * (sum_bit_col278)) * (sum_bit_col290)))
                    * (2048)))
                + ((((((sum_bit_col303) + (sum_bit_col279)) + (sum_bit_col291))
                    - ((2)
                        * ((((sum_bit_col303) * (sum_bit_col279))
                            + ((sum_bit_col279) * (sum_bit_col291)))
                            + ((sum_bit_col291) * (sum_bit_col303)))))
                    + ((((4) * (sum_bit_col303)) * (sum_bit_col279)) * (sum_bit_col291)))
                    * (4096)))
                + ((((((sum_bit_col304) + (sum_bit_col280)) + (sum_bit_col292))
                    - ((2)
                        * ((((sum_bit_col304) * (sum_bit_col280))
                            + ((sum_bit_col280) * (sum_bit_col292)))
                            + ((sum_bit_col292) * (sum_bit_col304)))))
                    + ((((4) * (sum_bit_col304)) * (sum_bit_col280)) * (sum_bit_col292)))
                    * (8192)))
                + ((((((sum_bit_col270) + (sum_bit_col281)) + (sum_bit_col293))
                    - ((2)
                        * ((((sum_bit_col270) * (sum_bit_col281))
                            + ((sum_bit_col281) * (sum_bit_col293)))
                            + ((sum_bit_col293) * (sum_bit_col270)))))
                    + ((((4) * (sum_bit_col270)) * (sum_bit_col281)) * (sum_bit_col293)))
                    * (16384)))
                + ((((((sum_bit_col271) + (sum_bit_col282)) + (sum_bit_col294))
                    - ((2)
                        * ((((sum_bit_col271) * (sum_bit_col282))
                            + ((sum_bit_col282) * (sum_bit_col294)))
                            + ((sum_bit_col294) * (sum_bit_col271)))))
                    + ((((4) * (sum_bit_col271)) * (sum_bit_col282)) * (sum_bit_col294)))
                    * (32768))))
            + ((((((((((((((((((((sum_bit_col289) * (sha256_bit_col56))
                + ((sha256_bit_col56) * (sha256_bit_col88)))
                + ((sha256_bit_col88) * (sum_bit_col289)))
                - ((((2) * (sum_bit_col289)) * (sha256_bit_col56))
                    * (sha256_bit_col88)))
                + ((((((sum_bit_col290) * (sha256_bit_col57))
                    + ((sha256_bit_col57) * (sha256_bit_col89)))
                    + ((sha256_bit_col89) * (sum_bit_col290)))
                    - ((((2) * (sum_bit_col290)) * (sha256_bit_col57))
                        * (sha256_bit_col89)))
                    * (2)))
                + ((((((sum_bit_col291) * (sha256_bit_col58))
                    + ((sha256_bit_col58) * (sha256_bit_col90)))
                    + ((sha256_bit_col90) * (sum_bit_col291)))
                    - ((((2) * (sum_bit_col291)) * (sha256_bit_col58))
                        * (sha256_bit_col90)))
                    * (4)))
                + ((((((sum_bit_col292) * (sha256_bit_col59))
                    + ((sha256_bit_col59) * (sha256_bit_col91)))
                    + ((sha256_bit_col91) * (sum_bit_col292)))
                    - ((((2) * (sum_bit_col292)) * (sha256_bit_col59))
                        * (sha256_bit_col91)))
                    * (8)))
                + ((((((sum_bit_col293) * (sha256_bit_col60))
                    + ((sha256_bit_col60) * (sha256_bit_col92)))
                    + ((sha256_bit_col92) * (sum_bit_col293)))
                    - ((((2) * (sum_bit_col293)) * (sha256_bit_col60))
                        * (sha256_bit_col92)))
                    * (16)))
                + ((((((sum_bit_col294) * (sha256_bit_col61))
                    + ((sha256_bit_col61) * (sha256_bit_col93)))
                    + ((sha256_bit_col93) * (sum_bit_col294)))
                    - ((((2) * (sum_bit_col294)) * (sha256_bit_col61))
                        * (sha256_bit_col93)))
                    * (32)))
                + ((((((sum_bit_col295) * (sha256_bit_col62))
                    + ((sha256_bit_col62) * (sha256_bit_col94)))
                    + ((sha256_bit_col94) * (sum_bit_col295)))
                    - ((((2) * (sum_bit_col295)) * (sha256_bit_col62))
                        * (sha256_bit_col94)))
                    * (64)))
                + ((((((sum_bit_col296) * (sha256_bit_col63))
                    + ((sha256_bit_col63) * (sha256_bit_col95)))
                    + ((sha256_bit_col95) * (sum_bit_col296)))
                    - ((((2) * (sum_bit_col296)) * (sha256_bit_col63))
                        * (sha256_bit_col95)))
                    * (128)))
                + ((((((sum_bit_col297) * (sha256_bit_col64))
                    + ((sha256_bit_col64) * (sha256_bit_col96)))
                    + ((sha256_bit_col96) * (sum_bit_col297)))
                    - ((((2) * (sum_bit_col297)) * (sha256_bit_col64))
                        * (sha256_bit_col96)))
                    * (256)))
                + ((((((sum_bit_col298) * (sha256_bit_col65))
                    + ((sha256_bit_col65) * (sha256_bit_col97)))
                    + ((sha256_bit_col97) * (sum_bit_col298)))
                    - ((((2) * (sum_bit_col298)) * (sha256_bit_col65))
                        * (sha256_bit_col97)))
                    * (512)))
                + ((((((sum_bit_col299) * (sha256_bit_col66))
                    + ((sha256_bit_col66) * (sha256_bit_col98)))
                    + ((sha256_bit_col98) * (sum_bit_col299)))
                    - ((((2) * (sum_bit_col299)) * (sha256_bit_col66))
                        * (sha256_bit_col98)))
                    * (1024)))
                + ((((((sum_bit_col300) * (sha256_bit_col67))
                    + ((sha256_bit_col67) * (sha256_bit_col99)))
                    + ((sha256_bit_col99) * (sum_bit_col300)))
                    - ((((2) * (sum_bit_col300)) * (sha256_bit_col67))
                        * (sha256_bit_col99)))
                    * (2048)))
                + ((((((sum_bit_col301) * (sha256_bit_col68))
                    + ((sha256_bit_col68) * (sha256_bit_col100)))
                    + ((sha256_bit_col100) * (sum_bit_col301)))
                    - ((((2) * (sum_bit_col301)) * (sha256_bit_col68))
                        * (sha256_bit_col100)))
                    * (4096)))
                + ((((((sum_bit_col302) * (sha256_bit_col69))
                    + ((sha256_bit_col69) * (sha256_bit_col101)))
                    + ((sha256_bit_col101) * (sum_bit_col302)))
                    - ((((2) * (sum_bit_col302)) * (sha256_bit_col69))
                        * (sha256_bit_col101)))
                    * (8192)))
                + ((((((sum_bit_col303) * (sha256_bit_col70))
                    + ((sha256_bit_col70) * (sha256_bit_col102)))
                    + ((sha256_bit_col102) * (sum_bit_col303)))
                    - ((((2) * (sum_bit_col303)) * (sha256_bit_col70))
                        * (sha256_bit_col102)))
                    * (16384)))
                + ((((((sum_bit_col304) * (sha256_bit_col71))
                    + ((sha256_bit_col71) * (sha256_bit_col103)))
                    + ((sha256_bit_col103) * (sum_bit_col304)))
                    - ((((2) * (sum_bit_col304)) * (sha256_bit_col71)) * (sha256_bit_col103)))
                    * (32768))))
            + (((carry_lo_bit_col362) + ((carry_lo_bit_col363) * (2)))
                + ((carry_lo_bit_col364) * (4))))
            - ((((((((((((((((sum_bit_col365) + ((sum_bit_col366) * (2)))
                + ((sum_bit_col367) * (4)))
                + ((sum_bit_col368) * (8)))
                + ((sum_bit_col369) * (16)))
                + ((sum_bit_col370) * (32)))
                + ((sum_bit_col371) * (64)))
                + ((sum_bit_col372) * (128)))
                + ((sum_bit_col373) * (256)))
                + ((sum_bit_col374) * (512)))
                + ((sum_bit_col375) * (1024)))
                + ((sum_bit_col376) * (2048)))
                + ((sum_bit_col377) * (4096)))
                + ((sum_bit_col378) * (8192)))
                + ((sum_bit_col379) * (16384)))
                + ((sum_bit_col380) * (32768))))
            - ((65536)
                * (((carry_hi_bit_col381) + ((carry_hi_bit_col382) * (2)))
                    + ((carry_hi_bit_col383) * (4))))
    );
    acc.add_constraint(context, constraint_363_value);

    // bit is 0 or 1.
    let constraint_364_value = eval!(context, (sum_bit_col384) * ((sum_bit_col384) - (1)));
    acc.add_constraint(context, constraint_364_value);

    // bit is 0 or 1.
    let constraint_365_value = eval!(context, (sum_bit_col385) * ((sum_bit_col385) - (1)));
    acc.add_constraint(context, constraint_365_value);

    // bit is 0 or 1.
    let constraint_366_value = eval!(context, (sum_bit_col386) * ((sum_bit_col386) - (1)));
    acc.add_constraint(context, constraint_366_value);

    // bit is 0 or 1.
    let constraint_367_value = eval!(context, (sum_bit_col387) * ((sum_bit_col387) - (1)));
    acc.add_constraint(context, constraint_367_value);

    // bit is 0 or 1.
    let constraint_368_value = eval!(context, (sum_bit_col388) * ((sum_bit_col388) - (1)));
    acc.add_constraint(context, constraint_368_value);

    // bit is 0 or 1.
    let constraint_369_value = eval!(context, (sum_bit_col389) * ((sum_bit_col389) - (1)));
    acc.add_constraint(context, constraint_369_value);

    // bit is 0 or 1.
    let constraint_370_value = eval!(context, (sum_bit_col390) * ((sum_bit_col390) - (1)));
    acc.add_constraint(context, constraint_370_value);

    // bit is 0 or 1.
    let constraint_371_value = eval!(context, (sum_bit_col391) * ((sum_bit_col391) - (1)));
    acc.add_constraint(context, constraint_371_value);

    // bit is 0 or 1.
    let constraint_372_value = eval!(context, (sum_bit_col392) * ((sum_bit_col392) - (1)));
    acc.add_constraint(context, constraint_372_value);

    // bit is 0 or 1.
    let constraint_373_value = eval!(context, (sum_bit_col393) * ((sum_bit_col393) - (1)));
    acc.add_constraint(context, constraint_373_value);

    // bit is 0 or 1.
    let constraint_374_value = eval!(context, (sum_bit_col394) * ((sum_bit_col394) - (1)));
    acc.add_constraint(context, constraint_374_value);

    // bit is 0 or 1.
    let constraint_375_value = eval!(context, (sum_bit_col395) * ((sum_bit_col395) - (1)));
    acc.add_constraint(context, constraint_375_value);

    // bit is 0 or 1.
    let constraint_376_value = eval!(context, (sum_bit_col396) * ((sum_bit_col396) - (1)));
    acc.add_constraint(context, constraint_376_value);

    // bit is 0 or 1.
    let constraint_377_value = eval!(context, (sum_bit_col397) * ((sum_bit_col397) - (1)));
    acc.add_constraint(context, constraint_377_value);

    // bit is 0 or 1.
    let constraint_378_value = eval!(context, (sum_bit_col398) * ((sum_bit_col398) - (1)));
    acc.add_constraint(context, constraint_378_value);

    // bit is 0 or 1.
    let constraint_379_value = eval!(context, (sum_bit_col399) * ((sum_bit_col399) - (1)));
    acc.add_constraint(context, constraint_379_value);

    // bit is 0 or 1.
    let constraint_380_value =
        eval!(context, (carry_lo_bit_col400) * ((carry_lo_bit_col400) - (1)));
    acc.add_constraint(context, constraint_380_value);

    // bit is 0 or 1.
    let constraint_381_value =
        eval!(context, (carry_lo_bit_col401) * ((carry_lo_bit_col401) - (1)));
    acc.add_constraint(context, constraint_381_value);

    // bit is 0 or 1.
    let constraint_382_value =
        eval!(context, (carry_lo_bit_col402) * ((carry_lo_bit_col402) - (1)));
    acc.add_constraint(context, constraint_382_value);

    // sum low equation.
    let constraint_383_value = eval!(
        context,
        ((((((((((((((((((((((sha256_bit_col72) + ((sha256_bit_col73) * (2)))
            + ((sha256_bit_col74) * (4)))
            + ((sha256_bit_col75) * (8)))
            + ((sha256_bit_col76) * (16)))
            + ((sha256_bit_col77) * (32)))
            + ((sha256_bit_col78) * (64)))
            + ((sha256_bit_col79) * (128)))
            + ((sha256_bit_col80) * (256)))
            + ((sha256_bit_col81) * (512)))
            + ((sha256_bit_col82) * (1024)))
            + ((sha256_bit_col83) * (2048)))
            + ((sha256_bit_col84) * (4096)))
            + ((sha256_bit_col85) * (8192)))
            + ((sha256_bit_col86) * (16384)))
            + ((sha256_bit_col87) * (32768)))
            + ((((((((((((((((sha256_bit_col168) + ((sha256_bit_col169) * (2)))
                + ((sha256_bit_col170) * (4)))
                + ((sha256_bit_col171) * (8)))
                + ((sha256_bit_col172) * (16)))
                + ((sha256_bit_col173) * (32)))
                + ((sha256_bit_col174) * (64)))
                + ((sha256_bit_col175) * (128)))
                + ((sha256_bit_col176) * (256)))
                + ((sha256_bit_col177) * (512)))
                + ((sha256_bit_col178) * (1024)))
                + ((sha256_bit_col179) * (2048)))
                + ((sha256_bit_col180) * (4096)))
                + ((sha256_bit_col181) * (8192)))
                + ((sha256_bit_col182) * (16384)))
                + ((sha256_bit_col183) * (32768))))
            + ((((((((((((((((((((sum_bit_col314) + (sum_bit_col319))
                + (sum_bit_col336))
                - ((2)
                    * ((((sum_bit_col314) * (sum_bit_col319))
                        + ((sum_bit_col319) * (sum_bit_col336)))
                        + ((sum_bit_col336) * (sum_bit_col314)))))
                + ((((4) * (sum_bit_col314)) * (sum_bit_col319))
                    * (sum_bit_col336)))
                + ((((((sum_bit_col315) + (sum_bit_col320))
                    + (sum_bit_col337))
                    - ((2)
                        * ((((sum_bit_col315) * (sum_bit_col320))
                            + ((sum_bit_col320) * (sum_bit_col337)))
                            + ((sum_bit_col337) * (sum_bit_col315)))))
                    + ((((4) * (sum_bit_col315)) * (sum_bit_col320))
                        * (sum_bit_col337)))
                    * (2)))
                + ((((((sum_bit_col316) + (sum_bit_col321))
                    + (sum_bit_col338))
                    - ((2)
                        * ((((sum_bit_col316) * (sum_bit_col321))
                            + ((sum_bit_col321) * (sum_bit_col338)))
                            + ((sum_bit_col338) * (sum_bit_col316)))))
                    + ((((4) * (sum_bit_col316)) * (sum_bit_col321))
                        * (sum_bit_col338)))
                    * (4)))
                + ((((((sum_bit_col317) + (sum_bit_col322))
                    + (sum_bit_col339))
                    - ((2)
                        * ((((sum_bit_col317) * (sum_bit_col322))
                            + ((sum_bit_col322) * (sum_bit_col339)))
                            + ((sum_bit_col339) * (sum_bit_col317)))))
                    + ((((4) * (sum_bit_col317)) * (sum_bit_col322))
                        * (sum_bit_col339)))
                    * (8)))
                + ((((((sum_bit_col318) + (sum_bit_col323)) + (sum_bit_col340))
                    - ((2)
                        * ((((sum_bit_col318) * (sum_bit_col323))
                            + ((sum_bit_col323) * (sum_bit_col340)))
                            + ((sum_bit_col340) * (sum_bit_col318)))))
                    + ((((4) * (sum_bit_col318)) * (sum_bit_col323))
                        * (sum_bit_col340)))
                    * (16)))
                + ((((((sum_bit_col319) + (sum_bit_col327)) + (sum_bit_col341))
                    - ((2)
                        * ((((sum_bit_col319) * (sum_bit_col327))
                            + ((sum_bit_col327) * (sum_bit_col341)))
                            + ((sum_bit_col341) * (sum_bit_col319)))))
                    + ((((4) * (sum_bit_col319)) * (sum_bit_col327))
                        * (sum_bit_col341)))
                    * (32)))
                + ((((((sum_bit_col320) + (sum_bit_col328)) + (sum_bit_col342))
                    - ((2)
                        * ((((sum_bit_col320) * (sum_bit_col328))
                            + ((sum_bit_col328) * (sum_bit_col342)))
                            + ((sum_bit_col342) * (sum_bit_col320)))))
                    + ((((4) * (sum_bit_col320)) * (sum_bit_col328))
                        * (sum_bit_col342)))
                    * (64)))
                + ((((((sum_bit_col321) + (sum_bit_col329)) + (sum_bit_col308))
                    - ((2)
                        * ((((sum_bit_col321) * (sum_bit_col329))
                            + ((sum_bit_col329) * (sum_bit_col308)))
                            + ((sum_bit_col308) * (sum_bit_col321)))))
                    + ((((4) * (sum_bit_col321)) * (sum_bit_col329))
                        * (sum_bit_col308)))
                    * (128)))
                + ((((((sum_bit_col322) + (sum_bit_col330)) + (sum_bit_col309))
                    - ((2)
                        * ((((sum_bit_col322) * (sum_bit_col330))
                            + ((sum_bit_col330) * (sum_bit_col309)))
                            + ((sum_bit_col309) * (sum_bit_col322)))))
                    + ((((4) * (sum_bit_col322)) * (sum_bit_col330))
                        * (sum_bit_col309)))
                    * (256)))
                + ((((((sum_bit_col323) + (sum_bit_col331)) + (sum_bit_col310))
                    - ((2)
                        * ((((sum_bit_col323) * (sum_bit_col331))
                            + ((sum_bit_col331) * (sum_bit_col310)))
                            + ((sum_bit_col310) * (sum_bit_col323)))))
                    + ((((4) * (sum_bit_col323)) * (sum_bit_col331))
                        * (sum_bit_col310)))
                    * (512)))
                + ((((((sum_bit_col327) + (sum_bit_col332)) + (sum_bit_col311))
                    - ((2)
                        * ((((sum_bit_col327) * (sum_bit_col332))
                            + ((sum_bit_col332) * (sum_bit_col311)))
                            + ((sum_bit_col311) * (sum_bit_col327)))))
                    + ((((4) * (sum_bit_col327)) * (sum_bit_col332))
                        * (sum_bit_col311)))
                    * (1024)))
                + ((((((sum_bit_col328) + (sum_bit_col333)) + (sum_bit_col312))
                    - ((2)
                        * ((((sum_bit_col328) * (sum_bit_col333))
                            + ((sum_bit_col333) * (sum_bit_col312)))
                            + ((sum_bit_col312) * (sum_bit_col328)))))
                    + ((((4) * (sum_bit_col328)) * (sum_bit_col333))
                        * (sum_bit_col312)))
                    * (2048)))
                + ((((((sum_bit_col329) + (sum_bit_col334)) + (sum_bit_col313))
                    - ((2)
                        * ((((sum_bit_col329) * (sum_bit_col334))
                            + ((sum_bit_col334) * (sum_bit_col313)))
                            + ((sum_bit_col313) * (sum_bit_col329)))))
                    + ((((4) * (sum_bit_col329)) * (sum_bit_col334)) * (sum_bit_col313)))
                    * (4096)))
                + ((((((sum_bit_col330) + (sum_bit_col335)) + (sum_bit_col314))
                    - ((2)
                        * ((((sum_bit_col330) * (sum_bit_col335))
                            + ((sum_bit_col335) * (sum_bit_col314)))
                            + ((sum_bit_col314) * (sum_bit_col330)))))
                    + ((((4) * (sum_bit_col330)) * (sum_bit_col335)) * (sum_bit_col314)))
                    * (8192)))
                + ((((((sum_bit_col331) + (sum_bit_col336)) + (sum_bit_col315))
                    - ((2)
                        * ((((sum_bit_col331) * (sum_bit_col336))
                            + ((sum_bit_col336) * (sum_bit_col315)))
                            + ((sum_bit_col315) * (sum_bit_col331)))))
                    + ((((4) * (sum_bit_col331)) * (sum_bit_col336)) * (sum_bit_col315)))
                    * (16384)))
                + ((((((sum_bit_col332) + (sum_bit_col337)) + (sum_bit_col316))
                    - ((2)
                        * ((((sum_bit_col332) * (sum_bit_col337))
                            + ((sum_bit_col337) * (sum_bit_col316)))
                            + ((sum_bit_col316) * (sum_bit_col332)))))
                    + ((((4) * (sum_bit_col332)) * (sum_bit_col337)) * (sum_bit_col316)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col136)
                + ((sum_bit_col308) * ((sum_bit_col232) - (sha256_bit_col136))))
                + (((sha256_bit_col137)
                    + ((sum_bit_col309)
                        * ((sum_bit_col233) - (sha256_bit_col137))))
                    * (2)))
                + (((sha256_bit_col138)
                    + ((sum_bit_col310)
                        * ((sum_bit_col234) - (sha256_bit_col138))))
                    * (4)))
                + (((sha256_bit_col139)
                    + ((sum_bit_col311)
                        * ((sum_bit_col235) - (sha256_bit_col139))))
                    * (8)))
                + (((sha256_bit_col140)
                    + ((sum_bit_col312)
                        * ((sum_bit_col236) - (sha256_bit_col140))))
                    * (16)))
                + (((sha256_bit_col141)
                    + ((sum_bit_col313)
                        * ((sum_bit_col237) - (sha256_bit_col141))))
                    * (32)))
                + (((sha256_bit_col142)
                    + ((sum_bit_col314) * ((sum_bit_col238) - (sha256_bit_col142))))
                    * (64)))
                + (((sha256_bit_col143)
                    + ((sum_bit_col315) * ((sum_bit_col239) - (sha256_bit_col143))))
                    * (128)))
                + (((sha256_bit_col144)
                    + ((sum_bit_col316) * ((sum_bit_col240) - (sha256_bit_col144))))
                    * (256)))
                + (((sha256_bit_col145)
                    + ((sum_bit_col317) * ((sum_bit_col241) - (sha256_bit_col145))))
                    * (512)))
                + (((sha256_bit_col146)
                    + ((sum_bit_col318) * ((sum_bit_col242) - (sha256_bit_col146))))
                    * (1024)))
                + (((sha256_bit_col147)
                    + ((sum_bit_col319) * ((sum_bit_col243) - (sha256_bit_col147))))
                    * (2048)))
                + (((sha256_bit_col148)
                    + ((sum_bit_col320) * ((sum_bit_col244) - (sha256_bit_col148))))
                    * (4096)))
                + (((sha256_bit_col149)
                    + ((sum_bit_col321) * ((sum_bit_col245) - (sha256_bit_col149))))
                    * (8192)))
                + (((sha256_bit_col150)
                    + ((sum_bit_col322) * ((sum_bit_col246) - (sha256_bit_col150))))
                    * (16384)))
                + (((sha256_bit_col151)
                    + ((sum_bit_col323) * ((sum_bit_col247) - (sha256_bit_col151))))
                    * (32768))))
            + (sha256_rounds_k_lo_2))
            + (input_w_2_limb_0_col20))
            - ((((((((((((((((sum_bit_col384) + ((sum_bit_col385) * (2)))
                + ((sum_bit_col386) * (4)))
                + ((sum_bit_col387) * (8)))
                + ((sum_bit_col388) * (16)))
                + ((sum_bit_col389) * (32)))
                + ((sum_bit_col390) * (64)))
                + ((sum_bit_col391) * (128)))
                + ((sum_bit_col392) * (256)))
                + ((sum_bit_col393) * (512)))
                + ((sum_bit_col394) * (1024)))
                + ((sum_bit_col395) * (2048)))
                + ((sum_bit_col396) * (4096)))
                + ((sum_bit_col397) * (8192)))
                + ((sum_bit_col398) * (16384)))
                + ((sum_bit_col399) * (32768))))
            - ((65536)
                * (((carry_lo_bit_col400) + ((carry_lo_bit_col401) * (2)))
                    + ((carry_lo_bit_col402) * (4))))
    );
    acc.add_constraint(context, constraint_383_value);

    // bit is 0 or 1.
    let constraint_384_value = eval!(context, (sum_bit_col403) * ((sum_bit_col403) - (1)));
    acc.add_constraint(context, constraint_384_value);

    // bit is 0 or 1.
    let constraint_385_value = eval!(context, (sum_bit_col404) * ((sum_bit_col404) - (1)));
    acc.add_constraint(context, constraint_385_value);

    // bit is 0 or 1.
    let constraint_386_value = eval!(context, (sum_bit_col405) * ((sum_bit_col405) - (1)));
    acc.add_constraint(context, constraint_386_value);

    // bit is 0 or 1.
    let constraint_387_value = eval!(context, (sum_bit_col406) * ((sum_bit_col406) - (1)));
    acc.add_constraint(context, constraint_387_value);

    // bit is 0 or 1.
    let constraint_388_value = eval!(context, (sum_bit_col407) * ((sum_bit_col407) - (1)));
    acc.add_constraint(context, constraint_388_value);

    // bit is 0 or 1.
    let constraint_389_value = eval!(context, (sum_bit_col408) * ((sum_bit_col408) - (1)));
    acc.add_constraint(context, constraint_389_value);

    // bit is 0 or 1.
    let constraint_390_value = eval!(context, (sum_bit_col409) * ((sum_bit_col409) - (1)));
    acc.add_constraint(context, constraint_390_value);

    // bit is 0 or 1.
    let constraint_391_value = eval!(context, (sum_bit_col410) * ((sum_bit_col410) - (1)));
    acc.add_constraint(context, constraint_391_value);

    // bit is 0 or 1.
    let constraint_392_value = eval!(context, (sum_bit_col411) * ((sum_bit_col411) - (1)));
    acc.add_constraint(context, constraint_392_value);

    // bit is 0 or 1.
    let constraint_393_value = eval!(context, (sum_bit_col412) * ((sum_bit_col412) - (1)));
    acc.add_constraint(context, constraint_393_value);

    // bit is 0 or 1.
    let constraint_394_value = eval!(context, (sum_bit_col413) * ((sum_bit_col413) - (1)));
    acc.add_constraint(context, constraint_394_value);

    // bit is 0 or 1.
    let constraint_395_value = eval!(context, (sum_bit_col414) * ((sum_bit_col414) - (1)));
    acc.add_constraint(context, constraint_395_value);

    // bit is 0 or 1.
    let constraint_396_value = eval!(context, (sum_bit_col415) * ((sum_bit_col415) - (1)));
    acc.add_constraint(context, constraint_396_value);

    // bit is 0 or 1.
    let constraint_397_value = eval!(context, (sum_bit_col416) * ((sum_bit_col416) - (1)));
    acc.add_constraint(context, constraint_397_value);

    // bit is 0 or 1.
    let constraint_398_value = eval!(context, (sum_bit_col417) * ((sum_bit_col417) - (1)));
    acc.add_constraint(context, constraint_398_value);

    // bit is 0 or 1.
    let constraint_399_value = eval!(context, (sum_bit_col418) * ((sum_bit_col418) - (1)));
    acc.add_constraint(context, constraint_399_value);

    // bit is 0 or 1.
    let constraint_400_value =
        eval!(context, (carry_hi_bit_col419) * ((carry_hi_bit_col419) - (1)));
    acc.add_constraint(context, constraint_400_value);

    // bit is 0 or 1.
    let constraint_401_value =
        eval!(context, (carry_hi_bit_col420) * ((carry_hi_bit_col420) - (1)));
    acc.add_constraint(context, constraint_401_value);

    // bit is 0 or 1.
    let constraint_402_value =
        eval!(context, (carry_hi_bit_col421) * ((carry_hi_bit_col421) - (1)));
    acc.add_constraint(context, constraint_402_value);

    // sum high equation.
    let constraint_403_value = eval!(
        context,
        (((((((((((((((((((((((sha256_bit_col88) + ((sha256_bit_col89) * (2)))
            + ((sha256_bit_col90) * (4)))
            + ((sha256_bit_col91) * (8)))
            + ((sha256_bit_col92) * (16)))
            + ((sha256_bit_col93) * (32)))
            + ((sha256_bit_col94) * (64)))
            + ((sha256_bit_col95) * (128)))
            + ((sha256_bit_col96) * (256)))
            + ((sha256_bit_col97) * (512)))
            + ((sha256_bit_col98) * (1024)))
            + ((sha256_bit_col99) * (2048)))
            + ((sha256_bit_col100) * (4096)))
            + ((sha256_bit_col101) * (8192)))
            + ((sha256_bit_col102) * (16384)))
            + ((sha256_bit_col103) * (32768)))
            + ((((((((((((((((sha256_bit_col184)
                + ((sha256_bit_col185) * (2)))
                + ((sha256_bit_col186) * (4)))
                + ((sha256_bit_col187) * (8)))
                + ((sha256_bit_col188) * (16)))
                + ((sha256_bit_col189) * (32)))
                + ((sha256_bit_col190) * (64)))
                + ((sha256_bit_col191) * (128)))
                + ((sha256_bit_col192) * (256)))
                + ((sha256_bit_col193) * (512)))
                + ((sha256_bit_col194) * (1024)))
                + ((sha256_bit_col195) * (2048)))
                + ((sha256_bit_col196) * (4096)))
                + ((sha256_bit_col197) * (8192)))
                + ((sha256_bit_col198) * (16384)))
                + ((sha256_bit_col199) * (32768))))
            + ((((((((((((((((((((sum_bit_col333) + (sum_bit_col338))
                + (sum_bit_col317))
                - ((2)
                    * ((((sum_bit_col333) * (sum_bit_col338))
                        + ((sum_bit_col338) * (sum_bit_col317)))
                        + ((sum_bit_col317) * (sum_bit_col333)))))
                + ((((4) * (sum_bit_col333)) * (sum_bit_col338))
                    * (sum_bit_col317)))
                + ((((((sum_bit_col334) + (sum_bit_col339))
                    + (sum_bit_col318))
                    - ((2)
                        * ((((sum_bit_col334) * (sum_bit_col339))
                            + ((sum_bit_col339) * (sum_bit_col318)))
                            + ((sum_bit_col318) * (sum_bit_col334)))))
                    + ((((4) * (sum_bit_col334)) * (sum_bit_col339))
                        * (sum_bit_col318)))
                    * (2)))
                + ((((((sum_bit_col335) + (sum_bit_col340))
                    + (sum_bit_col319))
                    - ((2)
                        * ((((sum_bit_col335) * (sum_bit_col340))
                            + ((sum_bit_col340) * (sum_bit_col319)))
                            + ((sum_bit_col319) * (sum_bit_col335)))))
                    + ((((4) * (sum_bit_col335)) * (sum_bit_col340))
                        * (sum_bit_col319)))
                    * (4)))
                + ((((((sum_bit_col336) + (sum_bit_col341))
                    + (sum_bit_col320))
                    - ((2)
                        * ((((sum_bit_col336) * (sum_bit_col341))
                            + ((sum_bit_col341) * (sum_bit_col320)))
                            + ((sum_bit_col320) * (sum_bit_col336)))))
                    + ((((4) * (sum_bit_col336)) * (sum_bit_col341))
                        * (sum_bit_col320)))
                    * (8)))
                + ((((((sum_bit_col337) + (sum_bit_col342))
                    + (sum_bit_col321))
                    - ((2)
                        * ((((sum_bit_col337) * (sum_bit_col342))
                            + ((sum_bit_col342) * (sum_bit_col321)))
                            + ((sum_bit_col321) * (sum_bit_col337)))))
                    + ((((4) * (sum_bit_col337)) * (sum_bit_col342))
                        * (sum_bit_col321)))
                    * (16)))
                + ((((((sum_bit_col338) + (sum_bit_col308)) + (sum_bit_col322))
                    - ((2)
                        * ((((sum_bit_col338) * (sum_bit_col308))
                            + ((sum_bit_col308) * (sum_bit_col322)))
                            + ((sum_bit_col322) * (sum_bit_col338)))))
                    + ((((4) * (sum_bit_col338)) * (sum_bit_col308))
                        * (sum_bit_col322)))
                    * (32)))
                + ((((((sum_bit_col339) + (sum_bit_col309)) + (sum_bit_col323))
                    - ((2)
                        * ((((sum_bit_col339) * (sum_bit_col309))
                            + ((sum_bit_col309) * (sum_bit_col323)))
                            + ((sum_bit_col323) * (sum_bit_col339)))))
                    + ((((4) * (sum_bit_col339)) * (sum_bit_col309))
                        * (sum_bit_col323)))
                    * (64)))
                + ((((((sum_bit_col340) + (sum_bit_col310)) + (sum_bit_col327))
                    - ((2)
                        * ((((sum_bit_col340) * (sum_bit_col310))
                            + ((sum_bit_col310) * (sum_bit_col327)))
                            + ((sum_bit_col327) * (sum_bit_col340)))))
                    + ((((4) * (sum_bit_col340)) * (sum_bit_col310))
                        * (sum_bit_col327)))
                    * (128)))
                + ((((((sum_bit_col341) + (sum_bit_col311)) + (sum_bit_col328))
                    - ((2)
                        * ((((sum_bit_col341) * (sum_bit_col311))
                            + ((sum_bit_col311) * (sum_bit_col328)))
                            + ((sum_bit_col328) * (sum_bit_col341)))))
                    + ((((4) * (sum_bit_col341)) * (sum_bit_col311))
                        * (sum_bit_col328)))
                    * (256)))
                + ((((((sum_bit_col342) + (sum_bit_col312)) + (sum_bit_col329))
                    - ((2)
                        * ((((sum_bit_col342) * (sum_bit_col312))
                            + ((sum_bit_col312) * (sum_bit_col329)))
                            + ((sum_bit_col329) * (sum_bit_col342)))))
                    + ((((4) * (sum_bit_col342)) * (sum_bit_col312))
                        * (sum_bit_col329)))
                    * (512)))
                + ((((((sum_bit_col308) + (sum_bit_col313)) + (sum_bit_col330))
                    - ((2)
                        * ((((sum_bit_col308) * (sum_bit_col313))
                            + ((sum_bit_col313) * (sum_bit_col330)))
                            + ((sum_bit_col330) * (sum_bit_col308)))))
                    + ((((4) * (sum_bit_col308)) * (sum_bit_col313))
                        * (sum_bit_col330)))
                    * (1024)))
                + ((((((sum_bit_col309) + (sum_bit_col314)) + (sum_bit_col331))
                    - ((2)
                        * ((((sum_bit_col309) * (sum_bit_col314))
                            + ((sum_bit_col314) * (sum_bit_col331)))
                            + ((sum_bit_col331) * (sum_bit_col309)))))
                    + ((((4) * (sum_bit_col309)) * (sum_bit_col314))
                        * (sum_bit_col331)))
                    * (2048)))
                + ((((((sum_bit_col310) + (sum_bit_col315)) + (sum_bit_col332))
                    - ((2)
                        * ((((sum_bit_col310) * (sum_bit_col315))
                            + ((sum_bit_col315) * (sum_bit_col332)))
                            + ((sum_bit_col332) * (sum_bit_col310)))))
                    + ((((4) * (sum_bit_col310)) * (sum_bit_col315))
                        * (sum_bit_col332)))
                    * (4096)))
                + ((((((sum_bit_col311) + (sum_bit_col316)) + (sum_bit_col333))
                    - ((2)
                        * ((((sum_bit_col311) * (sum_bit_col316))
                            + ((sum_bit_col316) * (sum_bit_col333)))
                            + ((sum_bit_col333) * (sum_bit_col311)))))
                    + ((((4) * (sum_bit_col311)) * (sum_bit_col316)) * (sum_bit_col333)))
                    * (8192)))
                + ((((((sum_bit_col312) + (sum_bit_col317)) + (sum_bit_col334))
                    - ((2)
                        * ((((sum_bit_col312) * (sum_bit_col317))
                            + ((sum_bit_col317) * (sum_bit_col334)))
                            + ((sum_bit_col334) * (sum_bit_col312)))))
                    + ((((4) * (sum_bit_col312)) * (sum_bit_col317)) * (sum_bit_col334)))
                    * (16384)))
                + ((((((sum_bit_col313) + (sum_bit_col318)) + (sum_bit_col335))
                    - ((2)
                        * ((((sum_bit_col313) * (sum_bit_col318))
                            + ((sum_bit_col318) * (sum_bit_col335)))
                            + ((sum_bit_col335) * (sum_bit_col313)))))
                    + ((((4) * (sum_bit_col313)) * (sum_bit_col318)) * (sum_bit_col335)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col152)
                + ((sum_bit_col327)
                    * ((sum_bit_col251) - (sha256_bit_col152))))
                + (((sha256_bit_col153)
                    + ((sum_bit_col328)
                        * ((sum_bit_col252) - (sha256_bit_col153))))
                    * (2)))
                + (((sha256_bit_col154)
                    + ((sum_bit_col329)
                        * ((sum_bit_col253) - (sha256_bit_col154))))
                    * (4)))
                + (((sha256_bit_col155)
                    + ((sum_bit_col330)
                        * ((sum_bit_col254) - (sha256_bit_col155))))
                    * (8)))
                + (((sha256_bit_col156)
                    + ((sum_bit_col331)
                        * ((sum_bit_col255) - (sha256_bit_col156))))
                    * (16)))
                + (((sha256_bit_col157)
                    + ((sum_bit_col332)
                        * ((sum_bit_col256) - (sha256_bit_col157))))
                    * (32)))
                + (((sha256_bit_col158)
                    + ((sum_bit_col333)
                        * ((sum_bit_col257) - (sha256_bit_col158))))
                    * (64)))
                + (((sha256_bit_col159)
                    + ((sum_bit_col334) * ((sum_bit_col258) - (sha256_bit_col159))))
                    * (128)))
                + (((sha256_bit_col160)
                    + ((sum_bit_col335) * ((sum_bit_col259) - (sha256_bit_col160))))
                    * (256)))
                + (((sha256_bit_col161)
                    + ((sum_bit_col336) * ((sum_bit_col260) - (sha256_bit_col161))))
                    * (512)))
                + (((sha256_bit_col162)
                    + ((sum_bit_col337) * ((sum_bit_col261) - (sha256_bit_col162))))
                    * (1024)))
                + (((sha256_bit_col163)
                    + ((sum_bit_col338) * ((sum_bit_col262) - (sha256_bit_col163))))
                    * (2048)))
                + (((sha256_bit_col164)
                    + ((sum_bit_col339) * ((sum_bit_col263) - (sha256_bit_col164))))
                    * (4096)))
                + (((sha256_bit_col165)
                    + ((sum_bit_col340) * ((sum_bit_col264) - (sha256_bit_col165))))
                    * (8192)))
                + (((sha256_bit_col166)
                    + ((sum_bit_col341) * ((sum_bit_col265) - (sha256_bit_col166))))
                    * (16384)))
                + (((sha256_bit_col167)
                    + ((sum_bit_col342) * ((sum_bit_col266) - (sha256_bit_col167))))
                    * (32768))))
            + (sha256_rounds_k_hi_2))
            + (input_w_2_limb_1_col21))
            + (((carry_lo_bit_col400) + ((carry_lo_bit_col401) * (2)))
                + ((carry_lo_bit_col402) * (4))))
            - ((((((((((((((((sum_bit_col403) + ((sum_bit_col404) * (2)))
                + ((sum_bit_col405) * (4)))
                + ((sum_bit_col406) * (8)))
                + ((sum_bit_col407) * (16)))
                + ((sum_bit_col408) * (32)))
                + ((sum_bit_col409) * (64)))
                + ((sum_bit_col410) * (128)))
                + ((sum_bit_col411) * (256)))
                + ((sum_bit_col412) * (512)))
                + ((sum_bit_col413) * (1024)))
                + ((sum_bit_col414) * (2048)))
                + ((sum_bit_col415) * (4096)))
                + ((sum_bit_col416) * (8192)))
                + ((sum_bit_col417) * (16384)))
                + ((sum_bit_col418) * (32768))))
            - ((65536)
                * (((carry_hi_bit_col419) + ((carry_hi_bit_col420) * (2)))
                    + ((carry_hi_bit_col421) * (4))))
    );
    acc.add_constraint(context, constraint_403_value);

    // bit is 0 or 1.
    let constraint_404_value = eval!(context, (sum_bit_col422) * ((sum_bit_col422) - (1)));
    acc.add_constraint(context, constraint_404_value);

    // bit is 0 or 1.
    let constraint_405_value = eval!(context, (sum_bit_col423) * ((sum_bit_col423) - (1)));
    acc.add_constraint(context, constraint_405_value);

    // bit is 0 or 1.
    let constraint_406_value = eval!(context, (sum_bit_col424) * ((sum_bit_col424) - (1)));
    acc.add_constraint(context, constraint_406_value);

    // bit is 0 or 1.
    let constraint_407_value = eval!(context, (sum_bit_col425) * ((sum_bit_col425) - (1)));
    acc.add_constraint(context, constraint_407_value);

    // bit is 0 or 1.
    let constraint_408_value = eval!(context, (sum_bit_col426) * ((sum_bit_col426) - (1)));
    acc.add_constraint(context, constraint_408_value);

    // bit is 0 or 1.
    let constraint_409_value = eval!(context, (sum_bit_col427) * ((sum_bit_col427) - (1)));
    acc.add_constraint(context, constraint_409_value);

    // bit is 0 or 1.
    let constraint_410_value = eval!(context, (sum_bit_col428) * ((sum_bit_col428) - (1)));
    acc.add_constraint(context, constraint_410_value);

    // bit is 0 or 1.
    let constraint_411_value = eval!(context, (sum_bit_col429) * ((sum_bit_col429) - (1)));
    acc.add_constraint(context, constraint_411_value);

    // bit is 0 or 1.
    let constraint_412_value = eval!(context, (sum_bit_col430) * ((sum_bit_col430) - (1)));
    acc.add_constraint(context, constraint_412_value);

    // bit is 0 or 1.
    let constraint_413_value = eval!(context, (sum_bit_col431) * ((sum_bit_col431) - (1)));
    acc.add_constraint(context, constraint_413_value);

    // bit is 0 or 1.
    let constraint_414_value = eval!(context, (sum_bit_col432) * ((sum_bit_col432) - (1)));
    acc.add_constraint(context, constraint_414_value);

    // bit is 0 or 1.
    let constraint_415_value = eval!(context, (sum_bit_col433) * ((sum_bit_col433) - (1)));
    acc.add_constraint(context, constraint_415_value);

    // bit is 0 or 1.
    let constraint_416_value = eval!(context, (sum_bit_col434) * ((sum_bit_col434) - (1)));
    acc.add_constraint(context, constraint_416_value);

    // bit is 0 or 1.
    let constraint_417_value = eval!(context, (sum_bit_col435) * ((sum_bit_col435) - (1)));
    acc.add_constraint(context, constraint_417_value);

    // bit is 0 or 1.
    let constraint_418_value = eval!(context, (sum_bit_col436) * ((sum_bit_col436) - (1)));
    acc.add_constraint(context, constraint_418_value);

    // bit is 0 or 1.
    let constraint_419_value = eval!(context, (sum_bit_col437) * ((sum_bit_col437) - (1)));
    acc.add_constraint(context, constraint_419_value);

    // bit is 0 or 1.
    let constraint_420_value =
        eval!(context, (carry_lo_bit_col438) * ((carry_lo_bit_col438) - (1)));
    acc.add_constraint(context, constraint_420_value);

    // bit is 0 or 1.
    let constraint_421_value =
        eval!(context, (carry_lo_bit_col439) * ((carry_lo_bit_col439) - (1)));
    acc.add_constraint(context, constraint_421_value);

    // bit is 0 or 1.
    let constraint_422_value =
        eval!(context, (carry_lo_bit_col440) * ((carry_lo_bit_col440) - (1)));
    acc.add_constraint(context, constraint_422_value);

    // sum low equation.
    let constraint_423_value = eval!(
        context,
        (((((((((((((((((((((((sha256_bit_col168)
            + ((sha256_bit_col169) * (2)))
            + ((sha256_bit_col170) * (4)))
            + ((sha256_bit_col171) * (8)))
            + ((sha256_bit_col172) * (16)))
            + ((sha256_bit_col173) * (32)))
            + ((sha256_bit_col174) * (64)))
            + ((sha256_bit_col175) * (128)))
            + ((sha256_bit_col176) * (256)))
            + ((sha256_bit_col177) * (512)))
            + ((sha256_bit_col178) * (1024)))
            + ((sha256_bit_col179) * (2048)))
            + ((sha256_bit_col180) * (4096)))
            + ((sha256_bit_col181) * (8192)))
            + ((sha256_bit_col182) * (16384)))
            + ((sha256_bit_col183) * (32768)))
            + ((((((((((((((((((((sum_bit_col314) + (sum_bit_col319))
                + (sum_bit_col336))
                - ((2)
                    * ((((sum_bit_col314) * (sum_bit_col319))
                        + ((sum_bit_col319) * (sum_bit_col336)))
                        + ((sum_bit_col336) * (sum_bit_col314)))))
                + ((((4) * (sum_bit_col314)) * (sum_bit_col319))
                    * (sum_bit_col336)))
                + ((((((sum_bit_col315) + (sum_bit_col320))
                    + (sum_bit_col337))
                    - ((2)
                        * ((((sum_bit_col315) * (sum_bit_col320))
                            + ((sum_bit_col320) * (sum_bit_col337)))
                            + ((sum_bit_col337) * (sum_bit_col315)))))
                    + ((((4) * (sum_bit_col315)) * (sum_bit_col320))
                        * (sum_bit_col337)))
                    * (2)))
                + ((((((sum_bit_col316) + (sum_bit_col321))
                    + (sum_bit_col338))
                    - ((2)
                        * ((((sum_bit_col316) * (sum_bit_col321))
                            + ((sum_bit_col321) * (sum_bit_col338)))
                            + ((sum_bit_col338) * (sum_bit_col316)))))
                    + ((((4) * (sum_bit_col316)) * (sum_bit_col321))
                        * (sum_bit_col338)))
                    * (4)))
                + ((((((sum_bit_col317) + (sum_bit_col322))
                    + (sum_bit_col339))
                    - ((2)
                        * ((((sum_bit_col317) * (sum_bit_col322))
                            + ((sum_bit_col322) * (sum_bit_col339)))
                            + ((sum_bit_col339) * (sum_bit_col317)))))
                    + ((((4) * (sum_bit_col317)) * (sum_bit_col322))
                        * (sum_bit_col339)))
                    * (8)))
                + ((((((sum_bit_col318) + (sum_bit_col323))
                    + (sum_bit_col340))
                    - ((2)
                        * ((((sum_bit_col318) * (sum_bit_col323))
                            + ((sum_bit_col323) * (sum_bit_col340)))
                            + ((sum_bit_col340) * (sum_bit_col318)))))
                    + ((((4) * (sum_bit_col318)) * (sum_bit_col323))
                        * (sum_bit_col340)))
                    * (16)))
                + ((((((sum_bit_col319) + (sum_bit_col327))
                    + (sum_bit_col341))
                    - ((2)
                        * ((((sum_bit_col319) * (sum_bit_col327))
                            + ((sum_bit_col327) * (sum_bit_col341)))
                            + ((sum_bit_col341) * (sum_bit_col319)))))
                    + ((((4) * (sum_bit_col319)) * (sum_bit_col327))
                        * (sum_bit_col341)))
                    * (32)))
                + ((((((sum_bit_col320) + (sum_bit_col328)) + (sum_bit_col342))
                    - ((2)
                        * ((((sum_bit_col320) * (sum_bit_col328))
                            + ((sum_bit_col328) * (sum_bit_col342)))
                            + ((sum_bit_col342) * (sum_bit_col320)))))
                    + ((((4) * (sum_bit_col320)) * (sum_bit_col328))
                        * (sum_bit_col342)))
                    * (64)))
                + ((((((sum_bit_col321) + (sum_bit_col329)) + (sum_bit_col308))
                    - ((2)
                        * ((((sum_bit_col321) * (sum_bit_col329))
                            + ((sum_bit_col329) * (sum_bit_col308)))
                            + ((sum_bit_col308) * (sum_bit_col321)))))
                    + ((((4) * (sum_bit_col321)) * (sum_bit_col329))
                        * (sum_bit_col308)))
                    * (128)))
                + ((((((sum_bit_col322) + (sum_bit_col330)) + (sum_bit_col309))
                    - ((2)
                        * ((((sum_bit_col322) * (sum_bit_col330))
                            + ((sum_bit_col330) * (sum_bit_col309)))
                            + ((sum_bit_col309) * (sum_bit_col322)))))
                    + ((((4) * (sum_bit_col322)) * (sum_bit_col330))
                        * (sum_bit_col309)))
                    * (256)))
                + ((((((sum_bit_col323) + (sum_bit_col331)) + (sum_bit_col310))
                    - ((2)
                        * ((((sum_bit_col323) * (sum_bit_col331))
                            + ((sum_bit_col331) * (sum_bit_col310)))
                            + ((sum_bit_col310) * (sum_bit_col323)))))
                    + ((((4) * (sum_bit_col323)) * (sum_bit_col331))
                        * (sum_bit_col310)))
                    * (512)))
                + ((((((sum_bit_col327) + (sum_bit_col332)) + (sum_bit_col311))
                    - ((2)
                        * ((((sum_bit_col327) * (sum_bit_col332))
                            + ((sum_bit_col332) * (sum_bit_col311)))
                            + ((sum_bit_col311) * (sum_bit_col327)))))
                    + ((((4) * (sum_bit_col327)) * (sum_bit_col332))
                        * (sum_bit_col311)))
                    * (1024)))
                + ((((((sum_bit_col328) + (sum_bit_col333)) + (sum_bit_col312))
                    - ((2)
                        * ((((sum_bit_col328) * (sum_bit_col333))
                            + ((sum_bit_col333) * (sum_bit_col312)))
                            + ((sum_bit_col312) * (sum_bit_col328)))))
                    + ((((4) * (sum_bit_col328)) * (sum_bit_col333))
                        * (sum_bit_col312)))
                    * (2048)))
                + ((((((sum_bit_col329) + (sum_bit_col334)) + (sum_bit_col313))
                    - ((2)
                        * ((((sum_bit_col329) * (sum_bit_col334))
                            + ((sum_bit_col334) * (sum_bit_col313)))
                            + ((sum_bit_col313) * (sum_bit_col329)))))
                    + ((((4) * (sum_bit_col329)) * (sum_bit_col334))
                        * (sum_bit_col313)))
                    * (4096)))
                + ((((((sum_bit_col330) + (sum_bit_col335)) + (sum_bit_col314))
                    - ((2)
                        * ((((sum_bit_col330) * (sum_bit_col335))
                            + ((sum_bit_col335) * (sum_bit_col314)))
                            + ((sum_bit_col314) * (sum_bit_col330)))))
                    + ((((4) * (sum_bit_col330)) * (sum_bit_col335))
                        * (sum_bit_col314)))
                    * (8192)))
                + ((((((sum_bit_col331) + (sum_bit_col336)) + (sum_bit_col315))
                    - ((2)
                        * ((((sum_bit_col331) * (sum_bit_col336))
                            + ((sum_bit_col336) * (sum_bit_col315)))
                            + ((sum_bit_col315) * (sum_bit_col331)))))
                    + ((((4) * (sum_bit_col331)) * (sum_bit_col336)) * (sum_bit_col315)))
                    * (16384)))
                + ((((((sum_bit_col332) + (sum_bit_col337)) + (sum_bit_col316))
                    - ((2)
                        * ((((sum_bit_col332) * (sum_bit_col337))
                            + ((sum_bit_col337) * (sum_bit_col316)))
                            + ((sum_bit_col316) * (sum_bit_col332)))))
                    + ((((4) * (sum_bit_col332)) * (sum_bit_col337)) * (sum_bit_col316)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col136)
                + ((sum_bit_col308)
                    * ((sum_bit_col232) - (sha256_bit_col136))))
                + (((sha256_bit_col137)
                    + ((sum_bit_col309)
                        * ((sum_bit_col233) - (sha256_bit_col137))))
                    * (2)))
                + (((sha256_bit_col138)
                    + ((sum_bit_col310)
                        * ((sum_bit_col234) - (sha256_bit_col138))))
                    * (4)))
                + (((sha256_bit_col139)
                    + ((sum_bit_col311)
                        * ((sum_bit_col235) - (sha256_bit_col139))))
                    * (8)))
                + (((sha256_bit_col140)
                    + ((sum_bit_col312)
                        * ((sum_bit_col236) - (sha256_bit_col140))))
                    * (16)))
                + (((sha256_bit_col141)
                    + ((sum_bit_col313)
                        * ((sum_bit_col237) - (sha256_bit_col141))))
                    * (32)))
                + (((sha256_bit_col142)
                    + ((sum_bit_col314)
                        * ((sum_bit_col238) - (sha256_bit_col142))))
                    * (64)))
                + (((sha256_bit_col143)
                    + ((sum_bit_col315)
                        * ((sum_bit_col239) - (sha256_bit_col143))))
                    * (128)))
                + (((sha256_bit_col144)
                    + ((sum_bit_col316) * ((sum_bit_col240) - (sha256_bit_col144))))
                    * (256)))
                + (((sha256_bit_col145)
                    + ((sum_bit_col317) * ((sum_bit_col241) - (sha256_bit_col145))))
                    * (512)))
                + (((sha256_bit_col146)
                    + ((sum_bit_col318) * ((sum_bit_col242) - (sha256_bit_col146))))
                    * (1024)))
                + (((sha256_bit_col147)
                    + ((sum_bit_col319) * ((sum_bit_col243) - (sha256_bit_col147))))
                    * (2048)))
                + (((sha256_bit_col148)
                    + ((sum_bit_col320) * ((sum_bit_col244) - (sha256_bit_col148))))
                    * (4096)))
                + (((sha256_bit_col149)
                    + ((sum_bit_col321) * ((sum_bit_col245) - (sha256_bit_col149))))
                    * (8192)))
                + (((sha256_bit_col150)
                    + ((sum_bit_col322) * ((sum_bit_col246) - (sha256_bit_col150))))
                    * (16384)))
                + (((sha256_bit_col151)
                    + ((sum_bit_col323) * ((sum_bit_col247) - (sha256_bit_col151))))
                    * (32768))))
            + (sha256_rounds_k_lo_2))
            + (input_w_2_limb_0_col20))
            + ((((((((((((((((((((sum_bit_col348) + (sum_bit_col359))
                + (sum_bit_col371))
                - ((2)
                    * ((((sum_bit_col348) * (sum_bit_col359))
                        + ((sum_bit_col359) * (sum_bit_col371)))
                        + ((sum_bit_col371) * (sum_bit_col348)))))
                + ((((4) * (sum_bit_col348)) * (sum_bit_col359))
                    * (sum_bit_col371)))
                + ((((((sum_bit_col349) + (sum_bit_col360))
                    + (sum_bit_col372))
                    - ((2)
                        * ((((sum_bit_col349) * (sum_bit_col360))
                            + ((sum_bit_col360) * (sum_bit_col372)))
                            + ((sum_bit_col372) * (sum_bit_col349)))))
                    + ((((4) * (sum_bit_col349)) * (sum_bit_col360))
                        * (sum_bit_col372)))
                    * (2)))
                + ((((((sum_bit_col350) + (sum_bit_col361)) + (sum_bit_col373))
                    - ((2)
                        * ((((sum_bit_col350) * (sum_bit_col361))
                            + ((sum_bit_col361) * (sum_bit_col373)))
                            + ((sum_bit_col373) * (sum_bit_col350)))))
                    + ((((4) * (sum_bit_col350)) * (sum_bit_col361))
                        * (sum_bit_col373)))
                    * (4)))
                + ((((((sum_bit_col351) + (sum_bit_col365)) + (sum_bit_col374))
                    - ((2)
                        * ((((sum_bit_col351) * (sum_bit_col365))
                            + ((sum_bit_col365) * (sum_bit_col374)))
                            + ((sum_bit_col374) * (sum_bit_col351)))))
                    + ((((4) * (sum_bit_col351)) * (sum_bit_col365))
                        * (sum_bit_col374)))
                    * (8)))
                + ((((((sum_bit_col352) + (sum_bit_col366)) + (sum_bit_col375))
                    - ((2)
                        * ((((sum_bit_col352) * (sum_bit_col366))
                            + ((sum_bit_col366) * (sum_bit_col375)))
                            + ((sum_bit_col375) * (sum_bit_col352)))))
                    + ((((4) * (sum_bit_col352)) * (sum_bit_col366))
                        * (sum_bit_col375)))
                    * (16)))
                + ((((((sum_bit_col353) + (sum_bit_col367)) + (sum_bit_col376))
                    - ((2)
                        * ((((sum_bit_col353) * (sum_bit_col367))
                            + ((sum_bit_col367) * (sum_bit_col376)))
                            + ((sum_bit_col376) * (sum_bit_col353)))))
                    + ((((4) * (sum_bit_col353)) * (sum_bit_col367))
                        * (sum_bit_col376)))
                    * (32)))
                + ((((((sum_bit_col354) + (sum_bit_col368)) + (sum_bit_col377))
                    - ((2)
                        * ((((sum_bit_col354) * (sum_bit_col368))
                            + ((sum_bit_col368) * (sum_bit_col377)))
                            + ((sum_bit_col377) * (sum_bit_col354)))))
                    + ((((4) * (sum_bit_col354)) * (sum_bit_col368))
                        * (sum_bit_col377)))
                    * (64)))
                + ((((((sum_bit_col355) + (sum_bit_col369)) + (sum_bit_col378))
                    - ((2)
                        * ((((sum_bit_col355) * (sum_bit_col369))
                            + ((sum_bit_col369) * (sum_bit_col378)))
                            + ((sum_bit_col378) * (sum_bit_col355)))))
                    + ((((4) * (sum_bit_col355)) * (sum_bit_col369))
                        * (sum_bit_col378)))
                    * (128)))
                + ((((((sum_bit_col356) + (sum_bit_col370)) + (sum_bit_col379))
                    - ((2)
                        * ((((sum_bit_col356) * (sum_bit_col370))
                            + ((sum_bit_col370) * (sum_bit_col379)))
                            + ((sum_bit_col379) * (sum_bit_col356)))))
                    + ((((4) * (sum_bit_col356)) * (sum_bit_col370))
                        * (sum_bit_col379)))
                    * (256)))
                + ((((((sum_bit_col357) + (sum_bit_col371)) + (sum_bit_col380))
                    - ((2)
                        * ((((sum_bit_col357) * (sum_bit_col371))
                            + ((sum_bit_col371) * (sum_bit_col380)))
                            + ((sum_bit_col380) * (sum_bit_col357)))))
                    + ((((4) * (sum_bit_col357)) * (sum_bit_col371))
                        * (sum_bit_col380)))
                    * (512)))
                + ((((((sum_bit_col358) + (sum_bit_col372)) + (sum_bit_col346))
                    - ((2)
                        * ((((sum_bit_col358) * (sum_bit_col372))
                            + ((sum_bit_col372) * (sum_bit_col346)))
                            + ((sum_bit_col346) * (sum_bit_col358)))))
                    + ((((4) * (sum_bit_col358)) * (sum_bit_col372)) * (sum_bit_col346)))
                    * (1024)))
                + ((((((sum_bit_col359) + (sum_bit_col373)) + (sum_bit_col347))
                    - ((2)
                        * ((((sum_bit_col359) * (sum_bit_col373))
                            + ((sum_bit_col373) * (sum_bit_col347)))
                            + ((sum_bit_col347) * (sum_bit_col359)))))
                    + ((((4) * (sum_bit_col359)) * (sum_bit_col373)) * (sum_bit_col347)))
                    * (2048)))
                + ((((((sum_bit_col360) + (sum_bit_col374)) + (sum_bit_col348))
                    - ((2)
                        * ((((sum_bit_col360) * (sum_bit_col374))
                            + ((sum_bit_col374) * (sum_bit_col348)))
                            + ((sum_bit_col348) * (sum_bit_col360)))))
                    + ((((4) * (sum_bit_col360)) * (sum_bit_col374)) * (sum_bit_col348)))
                    * (4096)))
                + ((((((sum_bit_col361) + (sum_bit_col375)) + (sum_bit_col349))
                    - ((2)
                        * ((((sum_bit_col361) * (sum_bit_col375))
                            + ((sum_bit_col375) * (sum_bit_col349)))
                            + ((sum_bit_col349) * (sum_bit_col361)))))
                    + ((((4) * (sum_bit_col361)) * (sum_bit_col375)) * (sum_bit_col349)))
                    * (8192)))
                + ((((((sum_bit_col365) + (sum_bit_col376)) + (sum_bit_col350))
                    - ((2)
                        * ((((sum_bit_col365) * (sum_bit_col376))
                            + ((sum_bit_col376) * (sum_bit_col350)))
                            + ((sum_bit_col350) * (sum_bit_col365)))))
                    + ((((4) * (sum_bit_col365)) * (sum_bit_col376)) * (sum_bit_col350)))
                    * (16384)))
                + ((((((sum_bit_col366) + (sum_bit_col377)) + (sum_bit_col351))
                    - ((2)
                        * ((((sum_bit_col366) * (sum_bit_col377))
                            + ((sum_bit_col377) * (sum_bit_col351)))
                            + ((sum_bit_col351) * (sum_bit_col366)))))
                    + ((((4) * (sum_bit_col366)) * (sum_bit_col377)) * (sum_bit_col351)))
                    * (32768))))
            + ((((((((((((((((((((sum_bit_col346) * (sum_bit_col270))
                + ((sum_bit_col270) * (sha256_bit_col40)))
                + ((sha256_bit_col40) * (sum_bit_col346)))
                - ((((2) * (sum_bit_col346)) * (sum_bit_col270))
                    * (sha256_bit_col40)))
                + ((((((sum_bit_col347) * (sum_bit_col271))
                    + ((sum_bit_col271) * (sha256_bit_col41)))
                    + ((sha256_bit_col41) * (sum_bit_col347)))
                    - ((((2) * (sum_bit_col347)) * (sum_bit_col271))
                        * (sha256_bit_col41)))
                    * (2)))
                + ((((((sum_bit_col348) * (sum_bit_col272))
                    + ((sum_bit_col272) * (sha256_bit_col42)))
                    + ((sha256_bit_col42) * (sum_bit_col348)))
                    - ((((2) * (sum_bit_col348)) * (sum_bit_col272))
                        * (sha256_bit_col42)))
                    * (4)))
                + ((((((sum_bit_col349) * (sum_bit_col273))
                    + ((sum_bit_col273) * (sha256_bit_col43)))
                    + ((sha256_bit_col43) * (sum_bit_col349)))
                    - ((((2) * (sum_bit_col349)) * (sum_bit_col273))
                        * (sha256_bit_col43)))
                    * (8)))
                + ((((((sum_bit_col350) * (sum_bit_col274))
                    + ((sum_bit_col274) * (sha256_bit_col44)))
                    + ((sha256_bit_col44) * (sum_bit_col350)))
                    - ((((2) * (sum_bit_col350)) * (sum_bit_col274))
                        * (sha256_bit_col44)))
                    * (16)))
                + ((((((sum_bit_col351) * (sum_bit_col275))
                    + ((sum_bit_col275) * (sha256_bit_col45)))
                    + ((sha256_bit_col45) * (sum_bit_col351)))
                    - ((((2) * (sum_bit_col351)) * (sum_bit_col275))
                        * (sha256_bit_col45)))
                    * (32)))
                + ((((((sum_bit_col352) * (sum_bit_col276))
                    + ((sum_bit_col276) * (sha256_bit_col46)))
                    + ((sha256_bit_col46) * (sum_bit_col352)))
                    - ((((2) * (sum_bit_col352)) * (sum_bit_col276))
                        * (sha256_bit_col46)))
                    * (64)))
                + ((((((sum_bit_col353) * (sum_bit_col277))
                    + ((sum_bit_col277) * (sha256_bit_col47)))
                    + ((sha256_bit_col47) * (sum_bit_col353)))
                    - ((((2) * (sum_bit_col353)) * (sum_bit_col277))
                        * (sha256_bit_col47)))
                    * (128)))
                + ((((((sum_bit_col354) * (sum_bit_col278))
                    + ((sum_bit_col278) * (sha256_bit_col48)))
                    + ((sha256_bit_col48) * (sum_bit_col354)))
                    - ((((2) * (sum_bit_col354)) * (sum_bit_col278))
                        * (sha256_bit_col48)))
                    * (256)))
                + ((((((sum_bit_col355) * (sum_bit_col279))
                    + ((sum_bit_col279) * (sha256_bit_col49)))
                    + ((sha256_bit_col49) * (sum_bit_col355)))
                    - ((((2) * (sum_bit_col355)) * (sum_bit_col279))
                        * (sha256_bit_col49)))
                    * (512)))
                + ((((((sum_bit_col356) * (sum_bit_col280))
                    + ((sum_bit_col280) * (sha256_bit_col50)))
                    + ((sha256_bit_col50) * (sum_bit_col356)))
                    - ((((2) * (sum_bit_col356)) * (sum_bit_col280))
                        * (sha256_bit_col50)))
                    * (1024)))
                + ((((((sum_bit_col357) * (sum_bit_col281))
                    + ((sum_bit_col281) * (sha256_bit_col51)))
                    + ((sha256_bit_col51) * (sum_bit_col357)))
                    - ((((2) * (sum_bit_col357)) * (sum_bit_col281)) * (sha256_bit_col51)))
                    * (2048)))
                + ((((((sum_bit_col358) * (sum_bit_col282))
                    + ((sum_bit_col282) * (sha256_bit_col52)))
                    + ((sha256_bit_col52) * (sum_bit_col358)))
                    - ((((2) * (sum_bit_col358)) * (sum_bit_col282)) * (sha256_bit_col52)))
                    * (4096)))
                + ((((((sum_bit_col359) * (sum_bit_col283))
                    + ((sum_bit_col283) * (sha256_bit_col53)))
                    + ((sha256_bit_col53) * (sum_bit_col359)))
                    - ((((2) * (sum_bit_col359)) * (sum_bit_col283)) * (sha256_bit_col53)))
                    * (8192)))
                + ((((((sum_bit_col360) * (sum_bit_col284))
                    + ((sum_bit_col284) * (sha256_bit_col54)))
                    + ((sha256_bit_col54) * (sum_bit_col360)))
                    - ((((2) * (sum_bit_col360)) * (sum_bit_col284)) * (sha256_bit_col54)))
                    * (16384)))
                + ((((((sum_bit_col361) * (sum_bit_col285))
                    + ((sum_bit_col285) * (sha256_bit_col55)))
                    + ((sha256_bit_col55) * (sum_bit_col361)))
                    - ((((2) * (sum_bit_col361)) * (sum_bit_col285)) * (sha256_bit_col55)))
                    * (32768))))
            - ((((((((((((((((sum_bit_col422) + ((sum_bit_col423) * (2)))
                + ((sum_bit_col424) * (4)))
                + ((sum_bit_col425) * (8)))
                + ((sum_bit_col426) * (16)))
                + ((sum_bit_col427) * (32)))
                + ((sum_bit_col428) * (64)))
                + ((sum_bit_col429) * (128)))
                + ((sum_bit_col430) * (256)))
                + ((sum_bit_col431) * (512)))
                + ((sum_bit_col432) * (1024)))
                + ((sum_bit_col433) * (2048)))
                + ((sum_bit_col434) * (4096)))
                + ((sum_bit_col435) * (8192)))
                + ((sum_bit_col436) * (16384)))
                + ((sum_bit_col437) * (32768))))
            - ((65536)
                * (((carry_lo_bit_col438) + ((carry_lo_bit_col439) * (2)))
                    + ((carry_lo_bit_col440) * (4))))
    );
    acc.add_constraint(context, constraint_423_value);

    // bit is 0 or 1.
    let constraint_424_value = eval!(context, (sum_bit_col441) * ((sum_bit_col441) - (1)));
    acc.add_constraint(context, constraint_424_value);

    // bit is 0 or 1.
    let constraint_425_value = eval!(context, (sum_bit_col442) * ((sum_bit_col442) - (1)));
    acc.add_constraint(context, constraint_425_value);

    // bit is 0 or 1.
    let constraint_426_value = eval!(context, (sum_bit_col443) * ((sum_bit_col443) - (1)));
    acc.add_constraint(context, constraint_426_value);

    // bit is 0 or 1.
    let constraint_427_value = eval!(context, (sum_bit_col444) * ((sum_bit_col444) - (1)));
    acc.add_constraint(context, constraint_427_value);

    // bit is 0 or 1.
    let constraint_428_value = eval!(context, (sum_bit_col445) * ((sum_bit_col445) - (1)));
    acc.add_constraint(context, constraint_428_value);

    // bit is 0 or 1.
    let constraint_429_value = eval!(context, (sum_bit_col446) * ((sum_bit_col446) - (1)));
    acc.add_constraint(context, constraint_429_value);

    // bit is 0 or 1.
    let constraint_430_value = eval!(context, (sum_bit_col447) * ((sum_bit_col447) - (1)));
    acc.add_constraint(context, constraint_430_value);

    // bit is 0 or 1.
    let constraint_431_value = eval!(context, (sum_bit_col448) * ((sum_bit_col448) - (1)));
    acc.add_constraint(context, constraint_431_value);

    // bit is 0 or 1.
    let constraint_432_value = eval!(context, (sum_bit_col449) * ((sum_bit_col449) - (1)));
    acc.add_constraint(context, constraint_432_value);

    // bit is 0 or 1.
    let constraint_433_value = eval!(context, (sum_bit_col450) * ((sum_bit_col450) - (1)));
    acc.add_constraint(context, constraint_433_value);

    // bit is 0 or 1.
    let constraint_434_value = eval!(context, (sum_bit_col451) * ((sum_bit_col451) - (1)));
    acc.add_constraint(context, constraint_434_value);

    // bit is 0 or 1.
    let constraint_435_value = eval!(context, (sum_bit_col452) * ((sum_bit_col452) - (1)));
    acc.add_constraint(context, constraint_435_value);

    // bit is 0 or 1.
    let constraint_436_value = eval!(context, (sum_bit_col453) * ((sum_bit_col453) - (1)));
    acc.add_constraint(context, constraint_436_value);

    // bit is 0 or 1.
    let constraint_437_value = eval!(context, (sum_bit_col454) * ((sum_bit_col454) - (1)));
    acc.add_constraint(context, constraint_437_value);

    // bit is 0 or 1.
    let constraint_438_value = eval!(context, (sum_bit_col455) * ((sum_bit_col455) - (1)));
    acc.add_constraint(context, constraint_438_value);

    // bit is 0 or 1.
    let constraint_439_value = eval!(context, (sum_bit_col456) * ((sum_bit_col456) - (1)));
    acc.add_constraint(context, constraint_439_value);

    // bit is 0 or 1.
    let constraint_440_value =
        eval!(context, (carry_hi_bit_col457) * ((carry_hi_bit_col457) - (1)));
    acc.add_constraint(context, constraint_440_value);

    // bit is 0 or 1.
    let constraint_441_value =
        eval!(context, (carry_hi_bit_col458) * ((carry_hi_bit_col458) - (1)));
    acc.add_constraint(context, constraint_441_value);

    // bit is 0 or 1.
    let constraint_442_value =
        eval!(context, (carry_hi_bit_col459) * ((carry_hi_bit_col459) - (1)));
    acc.add_constraint(context, constraint_442_value);

    // sum high equation.
    let constraint_443_value = eval!(
        context,
        ((((((((((((((((((((((((sha256_bit_col184)
            + ((sha256_bit_col185) * (2)))
            + ((sha256_bit_col186) * (4)))
            + ((sha256_bit_col187) * (8)))
            + ((sha256_bit_col188) * (16)))
            + ((sha256_bit_col189) * (32)))
            + ((sha256_bit_col190) * (64)))
            + ((sha256_bit_col191) * (128)))
            + ((sha256_bit_col192) * (256)))
            + ((sha256_bit_col193) * (512)))
            + ((sha256_bit_col194) * (1024)))
            + ((sha256_bit_col195) * (2048)))
            + ((sha256_bit_col196) * (4096)))
            + ((sha256_bit_col197) * (8192)))
            + ((sha256_bit_col198) * (16384)))
            + ((sha256_bit_col199) * (32768)))
            + ((((((((((((((((((((sum_bit_col333) + (sum_bit_col338))
                + (sum_bit_col317))
                - ((2)
                    * ((((sum_bit_col333) * (sum_bit_col338))
                        + ((sum_bit_col338) * (sum_bit_col317)))
                        + ((sum_bit_col317) * (sum_bit_col333)))))
                + ((((4) * (sum_bit_col333)) * (sum_bit_col338))
                    * (sum_bit_col317)))
                + ((((((sum_bit_col334) + (sum_bit_col339))
                    + (sum_bit_col318))
                    - ((2)
                        * ((((sum_bit_col334) * (sum_bit_col339))
                            + ((sum_bit_col339) * (sum_bit_col318)))
                            + ((sum_bit_col318) * (sum_bit_col334)))))
                    + ((((4) * (sum_bit_col334)) * (sum_bit_col339))
                        * (sum_bit_col318)))
                    * (2)))
                + ((((((sum_bit_col335) + (sum_bit_col340))
                    + (sum_bit_col319))
                    - ((2)
                        * ((((sum_bit_col335) * (sum_bit_col340))
                            + ((sum_bit_col340) * (sum_bit_col319)))
                            + ((sum_bit_col319) * (sum_bit_col335)))))
                    + ((((4) * (sum_bit_col335)) * (sum_bit_col340))
                        * (sum_bit_col319)))
                    * (4)))
                + ((((((sum_bit_col336) + (sum_bit_col341))
                    + (sum_bit_col320))
                    - ((2)
                        * ((((sum_bit_col336) * (sum_bit_col341))
                            + ((sum_bit_col341) * (sum_bit_col320)))
                            + ((sum_bit_col320) * (sum_bit_col336)))))
                    + ((((4) * (sum_bit_col336)) * (sum_bit_col341))
                        * (sum_bit_col320)))
                    * (8)))
                + ((((((sum_bit_col337) + (sum_bit_col342))
                    + (sum_bit_col321))
                    - ((2)
                        * ((((sum_bit_col337) * (sum_bit_col342))
                            + ((sum_bit_col342) * (sum_bit_col321)))
                            + ((sum_bit_col321) * (sum_bit_col337)))))
                    + ((((4) * (sum_bit_col337)) * (sum_bit_col342))
                        * (sum_bit_col321)))
                    * (16)))
                + ((((((sum_bit_col338) + (sum_bit_col308))
                    + (sum_bit_col322))
                    - ((2)
                        * ((((sum_bit_col338) * (sum_bit_col308))
                            + ((sum_bit_col308) * (sum_bit_col322)))
                            + ((sum_bit_col322) * (sum_bit_col338)))))
                    + ((((4) * (sum_bit_col338)) * (sum_bit_col308))
                        * (sum_bit_col322)))
                    * (32)))
                + ((((((sum_bit_col339) + (sum_bit_col309))
                    + (sum_bit_col323))
                    - ((2)
                        * ((((sum_bit_col339) * (sum_bit_col309))
                            + ((sum_bit_col309) * (sum_bit_col323)))
                            + ((sum_bit_col323) * (sum_bit_col339)))))
                    + ((((4) * (sum_bit_col339)) * (sum_bit_col309))
                        * (sum_bit_col323)))
                    * (64)))
                + ((((((sum_bit_col340) + (sum_bit_col310)) + (sum_bit_col327))
                    - ((2)
                        * ((((sum_bit_col340) * (sum_bit_col310))
                            + ((sum_bit_col310) * (sum_bit_col327)))
                            + ((sum_bit_col327) * (sum_bit_col340)))))
                    + ((((4) * (sum_bit_col340)) * (sum_bit_col310))
                        * (sum_bit_col327)))
                    * (128)))
                + ((((((sum_bit_col341) + (sum_bit_col311)) + (sum_bit_col328))
                    - ((2)
                        * ((((sum_bit_col341) * (sum_bit_col311))
                            + ((sum_bit_col311) * (sum_bit_col328)))
                            + ((sum_bit_col328) * (sum_bit_col341)))))
                    + ((((4) * (sum_bit_col341)) * (sum_bit_col311))
                        * (sum_bit_col328)))
                    * (256)))
                + ((((((sum_bit_col342) + (sum_bit_col312)) + (sum_bit_col329))
                    - ((2)
                        * ((((sum_bit_col342) * (sum_bit_col312))
                            + ((sum_bit_col312) * (sum_bit_col329)))
                            + ((sum_bit_col329) * (sum_bit_col342)))))
                    + ((((4) * (sum_bit_col342)) * (sum_bit_col312))
                        * (sum_bit_col329)))
                    * (512)))
                + ((((((sum_bit_col308) + (sum_bit_col313)) + (sum_bit_col330))
                    - ((2)
                        * ((((sum_bit_col308) * (sum_bit_col313))
                            + ((sum_bit_col313) * (sum_bit_col330)))
                            + ((sum_bit_col330) * (sum_bit_col308)))))
                    + ((((4) * (sum_bit_col308)) * (sum_bit_col313))
                        * (sum_bit_col330)))
                    * (1024)))
                + ((((((sum_bit_col309) + (sum_bit_col314)) + (sum_bit_col331))
                    - ((2)
                        * ((((sum_bit_col309) * (sum_bit_col314))
                            + ((sum_bit_col314) * (sum_bit_col331)))
                            + ((sum_bit_col331) * (sum_bit_col309)))))
                    + ((((4) * (sum_bit_col309)) * (sum_bit_col314))
                        * (sum_bit_col331)))
                    * (2048)))
                + ((((((sum_bit_col310) + (sum_bit_col315)) + (sum_bit_col332))
                    - ((2)
                        * ((((sum_bit_col310) * (sum_bit_col315))
                            + ((sum_bit_col315) * (sum_bit_col332)))
                            + ((sum_bit_col332) * (sum_bit_col310)))))
                    + ((((4) * (sum_bit_col310)) * (sum_bit_col315))
                        * (sum_bit_col332)))
                    * (4096)))
                + ((((((sum_bit_col311) + (sum_bit_col316)) + (sum_bit_col333))
                    - ((2)
                        * ((((sum_bit_col311) * (sum_bit_col316))
                            + ((sum_bit_col316) * (sum_bit_col333)))
                            + ((sum_bit_col333) * (sum_bit_col311)))))
                    + ((((4) * (sum_bit_col311)) * (sum_bit_col316))
                        * (sum_bit_col333)))
                    * (8192)))
                + ((((((sum_bit_col312) + (sum_bit_col317)) + (sum_bit_col334))
                    - ((2)
                        * ((((sum_bit_col312) * (sum_bit_col317))
                            + ((sum_bit_col317) * (sum_bit_col334)))
                            + ((sum_bit_col334) * (sum_bit_col312)))))
                    + ((((4) * (sum_bit_col312)) * (sum_bit_col317))
                        * (sum_bit_col334)))
                    * (16384)))
                + ((((((sum_bit_col313) + (sum_bit_col318)) + (sum_bit_col335))
                    - ((2)
                        * ((((sum_bit_col313) * (sum_bit_col318))
                            + ((sum_bit_col318) * (sum_bit_col335)))
                            + ((sum_bit_col335) * (sum_bit_col313)))))
                    + ((((4) * (sum_bit_col313)) * (sum_bit_col318)) * (sum_bit_col335)))
                    * (32768))))
            + (((((((((((((((((sha256_bit_col152)
                + ((sum_bit_col327)
                    * ((sum_bit_col251) - (sha256_bit_col152))))
                + (((sha256_bit_col153)
                    + ((sum_bit_col328)
                        * ((sum_bit_col252) - (sha256_bit_col153))))
                    * (2)))
                + (((sha256_bit_col154)
                    + ((sum_bit_col329)
                        * ((sum_bit_col253) - (sha256_bit_col154))))
                    * (4)))
                + (((sha256_bit_col155)
                    + ((sum_bit_col330)
                        * ((sum_bit_col254) - (sha256_bit_col155))))
                    * (8)))
                + (((sha256_bit_col156)
                    + ((sum_bit_col331)
                        * ((sum_bit_col255) - (sha256_bit_col156))))
                    * (16)))
                + (((sha256_bit_col157)
                    + ((sum_bit_col332)
                        * ((sum_bit_col256) - (sha256_bit_col157))))
                    * (32)))
                + (((sha256_bit_col158)
                    + ((sum_bit_col333)
                        * ((sum_bit_col257) - (sha256_bit_col158))))
                    * (64)))
                + (((sha256_bit_col159)
                    + ((sum_bit_col334)
                        * ((sum_bit_col258) - (sha256_bit_col159))))
                    * (128)))
                + (((sha256_bit_col160)
                    + ((sum_bit_col335)
                        * ((sum_bit_col259) - (sha256_bit_col160))))
                    * (256)))
                + (((sha256_bit_col161)
                    + ((sum_bit_col336) * ((sum_bit_col260) - (sha256_bit_col161))))
                    * (512)))
                + (((sha256_bit_col162)
                    + ((sum_bit_col337) * ((sum_bit_col261) - (sha256_bit_col162))))
                    * (1024)))
                + (((sha256_bit_col163)
                    + ((sum_bit_col338) * ((sum_bit_col262) - (sha256_bit_col163))))
                    * (2048)))
                + (((sha256_bit_col164)
                    + ((sum_bit_col339) * ((sum_bit_col263) - (sha256_bit_col164))))
                    * (4096)))
                + (((sha256_bit_col165)
                    + ((sum_bit_col340) * ((sum_bit_col264) - (sha256_bit_col165))))
                    * (8192)))
                + (((sha256_bit_col166)
                    + ((sum_bit_col341) * ((sum_bit_col265) - (sha256_bit_col166))))
                    * (16384)))
                + (((sha256_bit_col167)
                    + ((sum_bit_col342) * ((sum_bit_col266) - (sha256_bit_col167))))
                    * (32768))))
            + (sha256_rounds_k_hi_2))
            + (input_w_2_limb_1_col21))
            + ((((((((((((((((((((sum_bit_col367) + (sum_bit_col378))
                + (sum_bit_col352))
                - ((2)
                    * ((((sum_bit_col367) * (sum_bit_col378))
                        + ((sum_bit_col378) * (sum_bit_col352)))
                        + ((sum_bit_col352) * (sum_bit_col367)))))
                + ((((4) * (sum_bit_col367)) * (sum_bit_col378))
                    * (sum_bit_col352)))
                + ((((((sum_bit_col368) + (sum_bit_col379))
                    + (sum_bit_col353))
                    - ((2)
                        * ((((sum_bit_col368) * (sum_bit_col379))
                            + ((sum_bit_col379) * (sum_bit_col353)))
                            + ((sum_bit_col353) * (sum_bit_col368)))))
                    + ((((4) * (sum_bit_col368)) * (sum_bit_col379))
                        * (sum_bit_col353)))
                    * (2)))
                + ((((((sum_bit_col369) + (sum_bit_col380))
                    + (sum_bit_col354))
                    - ((2)
                        * ((((sum_bit_col369) * (sum_bit_col380))
                            + ((sum_bit_col380) * (sum_bit_col354)))
                            + ((sum_bit_col354) * (sum_bit_col369)))))
                    + ((((4) * (sum_bit_col369)) * (sum_bit_col380))
                        * (sum_bit_col354)))
                    * (4)))
                + ((((((sum_bit_col370) + (sum_bit_col346)) + (sum_bit_col355))
                    - ((2)
                        * ((((sum_bit_col370) * (sum_bit_col346))
                            + ((sum_bit_col346) * (sum_bit_col355)))
                            + ((sum_bit_col355) * (sum_bit_col370)))))
                    + ((((4) * (sum_bit_col370)) * (sum_bit_col346))
                        * (sum_bit_col355)))
                    * (8)))
                + ((((((sum_bit_col371) + (sum_bit_col347)) + (sum_bit_col356))
                    - ((2)
                        * ((((sum_bit_col371) * (sum_bit_col347))
                            + ((sum_bit_col347) * (sum_bit_col356)))
                            + ((sum_bit_col356) * (sum_bit_col371)))))
                    + ((((4) * (sum_bit_col371)) * (sum_bit_col347))
                        * (sum_bit_col356)))
                    * (16)))
                + ((((((sum_bit_col372) + (sum_bit_col348)) + (sum_bit_col357))
                    - ((2)
                        * ((((sum_bit_col372) * (sum_bit_col348))
                            + ((sum_bit_col348) * (sum_bit_col357)))
                            + ((sum_bit_col357) * (sum_bit_col372)))))
                    + ((((4) * (sum_bit_col372)) * (sum_bit_col348))
                        * (sum_bit_col357)))
                    * (32)))
                + ((((((sum_bit_col373) + (sum_bit_col349)) + (sum_bit_col358))
                    - ((2)
                        * ((((sum_bit_col373) * (sum_bit_col349))
                            + ((sum_bit_col349) * (sum_bit_col358)))
                            + ((sum_bit_col358) * (sum_bit_col373)))))
                    + ((((4) * (sum_bit_col373)) * (sum_bit_col349))
                        * (sum_bit_col358)))
                    * (64)))
                + ((((((sum_bit_col374) + (sum_bit_col350)) + (sum_bit_col359))
                    - ((2)
                        * ((((sum_bit_col374) * (sum_bit_col350))
                            + ((sum_bit_col350) * (sum_bit_col359)))
                            + ((sum_bit_col359) * (sum_bit_col374)))))
                    + ((((4) * (sum_bit_col374)) * (sum_bit_col350))
                        * (sum_bit_col359)))
                    * (128)))
                + ((((((sum_bit_col375) + (sum_bit_col351)) + (sum_bit_col360))
                    - ((2)
                        * ((((sum_bit_col375) * (sum_bit_col351))
                            + ((sum_bit_col351) * (sum_bit_col360)))
                            + ((sum_bit_col360) * (sum_bit_col375)))))
                    + ((((4) * (sum_bit_col375)) * (sum_bit_col351))
                        * (sum_bit_col360)))
                    * (256)))
                + ((((((sum_bit_col376) + (sum_bit_col352)) + (sum_bit_col361))
                    - ((2)
                        * ((((sum_bit_col376) * (sum_bit_col352))
                            + ((sum_bit_col352) * (sum_bit_col361)))
                            + ((sum_bit_col361) * (sum_bit_col376)))))
                    + ((((4) * (sum_bit_col376)) * (sum_bit_col352))
                        * (sum_bit_col361)))
                    * (512)))
                + ((((((sum_bit_col377) + (sum_bit_col353)) + (sum_bit_col365))
                    - ((2)
                        * ((((sum_bit_col377) * (sum_bit_col353))
                            + ((sum_bit_col353) * (sum_bit_col365)))
                            + ((sum_bit_col365) * (sum_bit_col377)))))
                    + ((((4) * (sum_bit_col377)) * (sum_bit_col353))
                        * (sum_bit_col365)))
                    * (1024)))
                + ((((((sum_bit_col378) + (sum_bit_col354)) + (sum_bit_col366))
                    - ((2)
                        * ((((sum_bit_col378) * (sum_bit_col354))
                            + ((sum_bit_col354) * (sum_bit_col366)))
                            + ((sum_bit_col366) * (sum_bit_col378)))))
                    + ((((4) * (sum_bit_col378)) * (sum_bit_col354)) * (sum_bit_col366)))
                    * (2048)))
                + ((((((sum_bit_col379) + (sum_bit_col355)) + (sum_bit_col367))
                    - ((2)
                        * ((((sum_bit_col379) * (sum_bit_col355))
                            + ((sum_bit_col355) * (sum_bit_col367)))
                            + ((sum_bit_col367) * (sum_bit_col379)))))
                    + ((((4) * (sum_bit_col379)) * (sum_bit_col355)) * (sum_bit_col367)))
                    * (4096)))
                + ((((((sum_bit_col380) + (sum_bit_col356)) + (sum_bit_col368))
                    - ((2)
                        * ((((sum_bit_col380) * (sum_bit_col356))
                            + ((sum_bit_col356) * (sum_bit_col368)))
                            + ((sum_bit_col368) * (sum_bit_col380)))))
                    + ((((4) * (sum_bit_col380)) * (sum_bit_col356)) * (sum_bit_col368)))
                    * (8192)))
                + ((((((sum_bit_col346) + (sum_bit_col357)) + (sum_bit_col369))
                    - ((2)
                        * ((((sum_bit_col346) * (sum_bit_col357))
                            + ((sum_bit_col357) * (sum_bit_col369)))
                            + ((sum_bit_col369) * (sum_bit_col346)))))
                    + ((((4) * (sum_bit_col346)) * (sum_bit_col357)) * (sum_bit_col369)))
                    * (16384)))
                + ((((((sum_bit_col347) + (sum_bit_col358)) + (sum_bit_col370))
                    - ((2)
                        * ((((sum_bit_col347) * (sum_bit_col358))
                            + ((sum_bit_col358) * (sum_bit_col370)))
                            + ((sum_bit_col370) * (sum_bit_col347)))))
                    + ((((4) * (sum_bit_col347)) * (sum_bit_col358)) * (sum_bit_col370)))
                    * (32768))))
            + ((((((((((((((((((((sum_bit_col365) * (sum_bit_col289))
                + ((sum_bit_col289) * (sha256_bit_col56)))
                + ((sha256_bit_col56) * (sum_bit_col365)))
                - ((((2) * (sum_bit_col365)) * (sum_bit_col289))
                    * (sha256_bit_col56)))
                + ((((((sum_bit_col366) * (sum_bit_col290))
                    + ((sum_bit_col290) * (sha256_bit_col57)))
                    + ((sha256_bit_col57) * (sum_bit_col366)))
                    - ((((2) * (sum_bit_col366)) * (sum_bit_col290))
                        * (sha256_bit_col57)))
                    * (2)))
                + ((((((sum_bit_col367) * (sum_bit_col291))
                    + ((sum_bit_col291) * (sha256_bit_col58)))
                    + ((sha256_bit_col58) * (sum_bit_col367)))
                    - ((((2) * (sum_bit_col367)) * (sum_bit_col291))
                        * (sha256_bit_col58)))
                    * (4)))
                + ((((((sum_bit_col368) * (sum_bit_col292))
                    + ((sum_bit_col292) * (sha256_bit_col59)))
                    + ((sha256_bit_col59) * (sum_bit_col368)))
                    - ((((2) * (sum_bit_col368)) * (sum_bit_col292))
                        * (sha256_bit_col59)))
                    * (8)))
                + ((((((sum_bit_col369) * (sum_bit_col293))
                    + ((sum_bit_col293) * (sha256_bit_col60)))
                    + ((sha256_bit_col60) * (sum_bit_col369)))
                    - ((((2) * (sum_bit_col369)) * (sum_bit_col293))
                        * (sha256_bit_col60)))
                    * (16)))
                + ((((((sum_bit_col370) * (sum_bit_col294))
                    + ((sum_bit_col294) * (sha256_bit_col61)))
                    + ((sha256_bit_col61) * (sum_bit_col370)))
                    - ((((2) * (sum_bit_col370)) * (sum_bit_col294))
                        * (sha256_bit_col61)))
                    * (32)))
                + ((((((sum_bit_col371) * (sum_bit_col295))
                    + ((sum_bit_col295) * (sha256_bit_col62)))
                    + ((sha256_bit_col62) * (sum_bit_col371)))
                    - ((((2) * (sum_bit_col371)) * (sum_bit_col295))
                        * (sha256_bit_col62)))
                    * (64)))
                + ((((((sum_bit_col372) * (sum_bit_col296))
                    + ((sum_bit_col296) * (sha256_bit_col63)))
                    + ((sha256_bit_col63) * (sum_bit_col372)))
                    - ((((2) * (sum_bit_col372)) * (sum_bit_col296))
                        * (sha256_bit_col63)))
                    * (128)))
                + ((((((sum_bit_col373) * (sum_bit_col297))
                    + ((sum_bit_col297) * (sha256_bit_col64)))
                    + ((sha256_bit_col64) * (sum_bit_col373)))
                    - ((((2) * (sum_bit_col373)) * (sum_bit_col297))
                        * (sha256_bit_col64)))
                    * (256)))
                + ((((((sum_bit_col374) * (sum_bit_col298))
                    + ((sum_bit_col298) * (sha256_bit_col65)))
                    + ((sha256_bit_col65) * (sum_bit_col374)))
                    - ((((2) * (sum_bit_col374)) * (sum_bit_col298))
                        * (sha256_bit_col65)))
                    * (512)))
                + ((((((sum_bit_col375) * (sum_bit_col299))
                    + ((sum_bit_col299) * (sha256_bit_col66)))
                    + ((sha256_bit_col66) * (sum_bit_col375)))
                    - ((((2) * (sum_bit_col375)) * (sum_bit_col299))
                        * (sha256_bit_col66)))
                    * (1024)))
                + ((((((sum_bit_col376) * (sum_bit_col300))
                    + ((sum_bit_col300) * (sha256_bit_col67)))
                    + ((sha256_bit_col67) * (sum_bit_col376)))
                    - ((((2) * (sum_bit_col376)) * (sum_bit_col300))
                        * (sha256_bit_col67)))
                    * (2048)))
                + ((((((sum_bit_col377) * (sum_bit_col301))
                    + ((sum_bit_col301) * (sha256_bit_col68)))
                    + ((sha256_bit_col68) * (sum_bit_col377)))
                    - ((((2) * (sum_bit_col377)) * (sum_bit_col301)) * (sha256_bit_col68)))
                    * (4096)))
                + ((((((sum_bit_col378) * (sum_bit_col302))
                    + ((sum_bit_col302) * (sha256_bit_col69)))
                    + ((sha256_bit_col69) * (sum_bit_col378)))
                    - ((((2) * (sum_bit_col378)) * (sum_bit_col302)) * (sha256_bit_col69)))
                    * (8192)))
                + ((((((sum_bit_col379) * (sum_bit_col303))
                    + ((sum_bit_col303) * (sha256_bit_col70)))
                    + ((sha256_bit_col70) * (sum_bit_col379)))
                    - ((((2) * (sum_bit_col379)) * (sum_bit_col303)) * (sha256_bit_col70)))
                    * (16384)))
                + ((((((sum_bit_col380) * (sum_bit_col304))
                    + ((sum_bit_col304) * (sha256_bit_col71)))
                    + ((sha256_bit_col71) * (sum_bit_col380)))
                    - ((((2) * (sum_bit_col380)) * (sum_bit_col304)) * (sha256_bit_col71)))
                    * (32768))))
            + (((carry_lo_bit_col438) + ((carry_lo_bit_col439) * (2)))
                + ((carry_lo_bit_col440) * (4))))
            - ((((((((((((((((sum_bit_col441) + ((sum_bit_col442) * (2)))
                + ((sum_bit_col443) * (4)))
                + ((sum_bit_col444) * (8)))
                + ((sum_bit_col445) * (16)))
                + ((sum_bit_col446) * (32)))
                + ((sum_bit_col447) * (64)))
                + ((sum_bit_col448) * (128)))
                + ((sum_bit_col449) * (256)))
                + ((sum_bit_col450) * (512)))
                + ((sum_bit_col451) * (1024)))
                + ((sum_bit_col452) * (2048)))
                + ((sum_bit_col453) * (4096)))
                + ((sum_bit_col454) * (8192)))
                + ((sum_bit_col455) * (16384)))
                + ((sum_bit_col456) * (32768))))
            - ((65536)
                * (((carry_hi_bit_col457) + ((carry_hi_bit_col458) * (2)))
                    + ((carry_hi_bit_col459) * (4))))
    );
    acc.add_constraint(context, constraint_443_value);

    // bit is 0 or 1.
    let constraint_444_value = eval!(context, (sum_bit_col460) * ((sum_bit_col460) - (1)));
    acc.add_constraint(context, constraint_444_value);

    // bit is 0 or 1.
    let constraint_445_value = eval!(context, (sum_bit_col461) * ((sum_bit_col461) - (1)));
    acc.add_constraint(context, constraint_445_value);

    // bit is 0 or 1.
    let constraint_446_value = eval!(context, (sum_bit_col462) * ((sum_bit_col462) - (1)));
    acc.add_constraint(context, constraint_446_value);

    // bit is 0 or 1.
    let constraint_447_value = eval!(context, (sum_bit_col463) * ((sum_bit_col463) - (1)));
    acc.add_constraint(context, constraint_447_value);

    // bit is 0 or 1.
    let constraint_448_value = eval!(context, (sum_bit_col464) * ((sum_bit_col464) - (1)));
    acc.add_constraint(context, constraint_448_value);

    // bit is 0 or 1.
    let constraint_449_value = eval!(context, (sum_bit_col465) * ((sum_bit_col465) - (1)));
    acc.add_constraint(context, constraint_449_value);

    // bit is 0 or 1.
    let constraint_450_value = eval!(context, (sum_bit_col466) * ((sum_bit_col466) - (1)));
    acc.add_constraint(context, constraint_450_value);

    // bit is 0 or 1.
    let constraint_451_value = eval!(context, (sum_bit_col467) * ((sum_bit_col467) - (1)));
    acc.add_constraint(context, constraint_451_value);

    // bit is 0 or 1.
    let constraint_452_value = eval!(context, (sum_bit_col468) * ((sum_bit_col468) - (1)));
    acc.add_constraint(context, constraint_452_value);

    // bit is 0 or 1.
    let constraint_453_value = eval!(context, (sum_bit_col469) * ((sum_bit_col469) - (1)));
    acc.add_constraint(context, constraint_453_value);

    // bit is 0 or 1.
    let constraint_454_value = eval!(context, (sum_bit_col470) * ((sum_bit_col470) - (1)));
    acc.add_constraint(context, constraint_454_value);

    // bit is 0 or 1.
    let constraint_455_value = eval!(context, (sum_bit_col471) * ((sum_bit_col471) - (1)));
    acc.add_constraint(context, constraint_455_value);

    // bit is 0 or 1.
    let constraint_456_value = eval!(context, (sum_bit_col472) * ((sum_bit_col472) - (1)));
    acc.add_constraint(context, constraint_456_value);

    // bit is 0 or 1.
    let constraint_457_value = eval!(context, (sum_bit_col473) * ((sum_bit_col473) - (1)));
    acc.add_constraint(context, constraint_457_value);

    // bit is 0 or 1.
    let constraint_458_value = eval!(context, (sum_bit_col474) * ((sum_bit_col474) - (1)));
    acc.add_constraint(context, constraint_458_value);

    // bit is 0 or 1.
    let constraint_459_value = eval!(context, (sum_bit_col475) * ((sum_bit_col475) - (1)));
    acc.add_constraint(context, constraint_459_value);

    // bit is 0 or 1.
    let constraint_460_value =
        eval!(context, (carry_lo_bit_col476) * ((carry_lo_bit_col476) - (1)));
    acc.add_constraint(context, constraint_460_value);

    // bit is 0 or 1.
    let constraint_461_value =
        eval!(context, (carry_lo_bit_col477) * ((carry_lo_bit_col477) - (1)));
    acc.add_constraint(context, constraint_461_value);

    // bit is 0 or 1.
    let constraint_462_value =
        eval!(context, (carry_lo_bit_col478) * ((carry_lo_bit_col478) - (1)));
    acc.add_constraint(context, constraint_462_value);

    // sum low equation.
    let constraint_463_value = eval!(
        context,
        ((((((((((((((((((((((sha256_bit_col40) + ((sha256_bit_col41) * (2)))
            + ((sha256_bit_col42) * (4)))
            + ((sha256_bit_col43) * (8)))
            + ((sha256_bit_col44) * (16)))
            + ((sha256_bit_col45) * (32)))
            + ((sha256_bit_col46) * (64)))
            + ((sha256_bit_col47) * (128)))
            + ((sha256_bit_col48) * (256)))
            + ((sha256_bit_col49) * (512)))
            + ((sha256_bit_col50) * (1024)))
            + ((sha256_bit_col51) * (2048)))
            + ((sha256_bit_col52) * (4096)))
            + ((sha256_bit_col53) * (8192)))
            + ((sha256_bit_col54) * (16384)))
            + ((sha256_bit_col55) * (32768)))
            + ((((((((((((((((sha256_bit_col136) + ((sha256_bit_col137) * (2)))
                + ((sha256_bit_col138) * (4)))
                + ((sha256_bit_col139) * (8)))
                + ((sha256_bit_col140) * (16)))
                + ((sha256_bit_col141) * (32)))
                + ((sha256_bit_col142) * (64)))
                + ((sha256_bit_col143) * (128)))
                + ((sha256_bit_col144) * (256)))
                + ((sha256_bit_col145) * (512)))
                + ((sha256_bit_col146) * (1024)))
                + ((sha256_bit_col147) * (2048)))
                + ((sha256_bit_col148) * (4096)))
                + ((sha256_bit_col149) * (8192)))
                + ((sha256_bit_col150) * (16384)))
                + ((sha256_bit_col151) * (32768))))
            + ((((((((((((((((((((sum_bit_col390) + (sum_bit_col395))
                + (sum_bit_col412))
                - ((2)
                    * ((((sum_bit_col390) * (sum_bit_col395))
                        + ((sum_bit_col395) * (sum_bit_col412)))
                        + ((sum_bit_col412) * (sum_bit_col390)))))
                + ((((4) * (sum_bit_col390)) * (sum_bit_col395))
                    * (sum_bit_col412)))
                + ((((((sum_bit_col391) + (sum_bit_col396))
                    + (sum_bit_col413))
                    - ((2)
                        * ((((sum_bit_col391) * (sum_bit_col396))
                            + ((sum_bit_col396) * (sum_bit_col413)))
                            + ((sum_bit_col413) * (sum_bit_col391)))))
                    + ((((4) * (sum_bit_col391)) * (sum_bit_col396))
                        * (sum_bit_col413)))
                    * (2)))
                + ((((((sum_bit_col392) + (sum_bit_col397))
                    + (sum_bit_col414))
                    - ((2)
                        * ((((sum_bit_col392) * (sum_bit_col397))
                            + ((sum_bit_col397) * (sum_bit_col414)))
                            + ((sum_bit_col414) * (sum_bit_col392)))))
                    + ((((4) * (sum_bit_col392)) * (sum_bit_col397))
                        * (sum_bit_col414)))
                    * (4)))
                + ((((((sum_bit_col393) + (sum_bit_col398))
                    + (sum_bit_col415))
                    - ((2)
                        * ((((sum_bit_col393) * (sum_bit_col398))
                            + ((sum_bit_col398) * (sum_bit_col415)))
                            + ((sum_bit_col415) * (sum_bit_col393)))))
                    + ((((4) * (sum_bit_col393)) * (sum_bit_col398))
                        * (sum_bit_col415)))
                    * (8)))
                + ((((((sum_bit_col394) + (sum_bit_col399)) + (sum_bit_col416))
                    - ((2)
                        * ((((sum_bit_col394) * (sum_bit_col399))
                            + ((sum_bit_col399) * (sum_bit_col416)))
                            + ((sum_bit_col416) * (sum_bit_col394)))))
                    + ((((4) * (sum_bit_col394)) * (sum_bit_col399))
                        * (sum_bit_col416)))
                    * (16)))
                + ((((((sum_bit_col395) + (sum_bit_col403)) + (sum_bit_col417))
                    - ((2)
                        * ((((sum_bit_col395) * (sum_bit_col403))
                            + ((sum_bit_col403) * (sum_bit_col417)))
                            + ((sum_bit_col417) * (sum_bit_col395)))))
                    + ((((4) * (sum_bit_col395)) * (sum_bit_col403))
                        * (sum_bit_col417)))
                    * (32)))
                + ((((((sum_bit_col396) + (sum_bit_col404)) + (sum_bit_col418))
                    - ((2)
                        * ((((sum_bit_col396) * (sum_bit_col404))
                            + ((sum_bit_col404) * (sum_bit_col418)))
                            + ((sum_bit_col418) * (sum_bit_col396)))))
                    + ((((4) * (sum_bit_col396)) * (sum_bit_col404))
                        * (sum_bit_col418)))
                    * (64)))
                + ((((((sum_bit_col397) + (sum_bit_col405)) + (sum_bit_col384))
                    - ((2)
                        * ((((sum_bit_col397) * (sum_bit_col405))
                            + ((sum_bit_col405) * (sum_bit_col384)))
                            + ((sum_bit_col384) * (sum_bit_col397)))))
                    + ((((4) * (sum_bit_col397)) * (sum_bit_col405))
                        * (sum_bit_col384)))
                    * (128)))
                + ((((((sum_bit_col398) + (sum_bit_col406)) + (sum_bit_col385))
                    - ((2)
                        * ((((sum_bit_col398) * (sum_bit_col406))
                            + ((sum_bit_col406) * (sum_bit_col385)))
                            + ((sum_bit_col385) * (sum_bit_col398)))))
                    + ((((4) * (sum_bit_col398)) * (sum_bit_col406))
                        * (sum_bit_col385)))
                    * (256)))
                + ((((((sum_bit_col399) + (sum_bit_col407)) + (sum_bit_col386))
                    - ((2)
                        * ((((sum_bit_col399) * (sum_bit_col407))
                            + ((sum_bit_col407) * (sum_bit_col386)))
                            + ((sum_bit_col386) * (sum_bit_col399)))))
                    + ((((4) * (sum_bit_col399)) * (sum_bit_col407))
                        * (sum_bit_col386)))
                    * (512)))
                + ((((((sum_bit_col403) + (sum_bit_col408)) + (sum_bit_col387))
                    - ((2)
                        * ((((sum_bit_col403) * (sum_bit_col408))
                            + ((sum_bit_col408) * (sum_bit_col387)))
                            + ((sum_bit_col387) * (sum_bit_col403)))))
                    + ((((4) * (sum_bit_col403)) * (sum_bit_col408))
                        * (sum_bit_col387)))
                    * (1024)))
                + ((((((sum_bit_col404) + (sum_bit_col409)) + (sum_bit_col388))
                    - ((2)
                        * ((((sum_bit_col404) * (sum_bit_col409))
                            + ((sum_bit_col409) * (sum_bit_col388)))
                            + ((sum_bit_col388) * (sum_bit_col404)))))
                    + ((((4) * (sum_bit_col404)) * (sum_bit_col409))
                        * (sum_bit_col388)))
                    * (2048)))
                + ((((((sum_bit_col405) + (sum_bit_col410)) + (sum_bit_col389))
                    - ((2)
                        * ((((sum_bit_col405) * (sum_bit_col410))
                            + ((sum_bit_col410) * (sum_bit_col389)))
                            + ((sum_bit_col389) * (sum_bit_col405)))))
                    + ((((4) * (sum_bit_col405)) * (sum_bit_col410)) * (sum_bit_col389)))
                    * (4096)))
                + ((((((sum_bit_col406) + (sum_bit_col411)) + (sum_bit_col390))
                    - ((2)
                        * ((((sum_bit_col406) * (sum_bit_col411))
                            + ((sum_bit_col411) * (sum_bit_col390)))
                            + ((sum_bit_col390) * (sum_bit_col406)))))
                    + ((((4) * (sum_bit_col406)) * (sum_bit_col411)) * (sum_bit_col390)))
                    * (8192)))
                + ((((((sum_bit_col407) + (sum_bit_col412)) + (sum_bit_col391))
                    - ((2)
                        * ((((sum_bit_col407) * (sum_bit_col412))
                            + ((sum_bit_col412) * (sum_bit_col391)))
                            + ((sum_bit_col391) * (sum_bit_col407)))))
                    + ((((4) * (sum_bit_col407)) * (sum_bit_col412)) * (sum_bit_col391)))
                    * (16384)))
                + ((((((sum_bit_col408) + (sum_bit_col413)) + (sum_bit_col392))
                    - ((2)
                        * ((((sum_bit_col408) * (sum_bit_col413))
                            + ((sum_bit_col413) * (sum_bit_col392)))
                            + ((sum_bit_col392) * (sum_bit_col408)))))
                    + ((((4) * (sum_bit_col408)) * (sum_bit_col413)) * (sum_bit_col392)))
                    * (32768))))
            + (((((((((((((((((sum_bit_col232)
                + ((sum_bit_col384) * ((sum_bit_col308) - (sum_bit_col232))))
                + (((sum_bit_col233)
                    + ((sum_bit_col385)
                        * ((sum_bit_col309) - (sum_bit_col233))))
                    * (2)))
                + (((sum_bit_col234)
                    + ((sum_bit_col386)
                        * ((sum_bit_col310) - (sum_bit_col234))))
                    * (4)))
                + (((sum_bit_col235)
                    + ((sum_bit_col387) * ((sum_bit_col311) - (sum_bit_col235))))
                    * (8)))
                + (((sum_bit_col236)
                    + ((sum_bit_col388) * ((sum_bit_col312) - (sum_bit_col236))))
                    * (16)))
                + (((sum_bit_col237)
                    + ((sum_bit_col389) * ((sum_bit_col313) - (sum_bit_col237))))
                    * (32)))
                + (((sum_bit_col238)
                    + ((sum_bit_col390) * ((sum_bit_col314) - (sum_bit_col238))))
                    * (64)))
                + (((sum_bit_col239)
                    + ((sum_bit_col391) * ((sum_bit_col315) - (sum_bit_col239))))
                    * (128)))
                + (((sum_bit_col240)
                    + ((sum_bit_col392) * ((sum_bit_col316) - (sum_bit_col240))))
                    * (256)))
                + (((sum_bit_col241)
                    + ((sum_bit_col393) * ((sum_bit_col317) - (sum_bit_col241))))
                    * (512)))
                + (((sum_bit_col242)
                    + ((sum_bit_col394) * ((sum_bit_col318) - (sum_bit_col242))))
                    * (1024)))
                + (((sum_bit_col243)
                    + ((sum_bit_col395) * ((sum_bit_col319) - (sum_bit_col243))))
                    * (2048)))
                + (((sum_bit_col244)
                    + ((sum_bit_col396) * ((sum_bit_col320) - (sum_bit_col244))))
                    * (4096)))
                + (((sum_bit_col245)
                    + ((sum_bit_col397) * ((sum_bit_col321) - (sum_bit_col245))))
                    * (8192)))
                + (((sum_bit_col246)
                    + ((sum_bit_col398) * ((sum_bit_col322) - (sum_bit_col246))))
                    * (16384)))
                + (((sum_bit_col247)
                    + ((sum_bit_col399) * ((sum_bit_col323) - (sum_bit_col247))))
                    * (32768))))
            + (sha256_rounds_k_lo_3))
            + (input_w_3_limb_0_col22))
            - ((((((((((((((((sum_bit_col460) + ((sum_bit_col461) * (2)))
                + ((sum_bit_col462) * (4)))
                + ((sum_bit_col463) * (8)))
                + ((sum_bit_col464) * (16)))
                + ((sum_bit_col465) * (32)))
                + ((sum_bit_col466) * (64)))
                + ((sum_bit_col467) * (128)))
                + ((sum_bit_col468) * (256)))
                + ((sum_bit_col469) * (512)))
                + ((sum_bit_col470) * (1024)))
                + ((sum_bit_col471) * (2048)))
                + ((sum_bit_col472) * (4096)))
                + ((sum_bit_col473) * (8192)))
                + ((sum_bit_col474) * (16384)))
                + ((sum_bit_col475) * (32768))))
            - ((65536)
                * (((carry_lo_bit_col476) + ((carry_lo_bit_col477) * (2)))
                    + ((carry_lo_bit_col478) * (4))))
    );
    acc.add_constraint(context, constraint_463_value);

    // bit is 0 or 1.
    let constraint_464_value = eval!(context, (sum_bit_col479) * ((sum_bit_col479) - (1)));
    acc.add_constraint(context, constraint_464_value);

    // bit is 0 or 1.
    let constraint_465_value = eval!(context, (sum_bit_col480) * ((sum_bit_col480) - (1)));
    acc.add_constraint(context, constraint_465_value);

    // bit is 0 or 1.
    let constraint_466_value = eval!(context, (sum_bit_col481) * ((sum_bit_col481) - (1)));
    acc.add_constraint(context, constraint_466_value);

    // bit is 0 or 1.
    let constraint_467_value = eval!(context, (sum_bit_col482) * ((sum_bit_col482) - (1)));
    acc.add_constraint(context, constraint_467_value);

    // bit is 0 or 1.
    let constraint_468_value = eval!(context, (sum_bit_col483) * ((sum_bit_col483) - (1)));
    acc.add_constraint(context, constraint_468_value);

    // bit is 0 or 1.
    let constraint_469_value = eval!(context, (sum_bit_col484) * ((sum_bit_col484) - (1)));
    acc.add_constraint(context, constraint_469_value);

    // bit is 0 or 1.
    let constraint_470_value = eval!(context, (sum_bit_col485) * ((sum_bit_col485) - (1)));
    acc.add_constraint(context, constraint_470_value);

    // bit is 0 or 1.
    let constraint_471_value = eval!(context, (sum_bit_col486) * ((sum_bit_col486) - (1)));
    acc.add_constraint(context, constraint_471_value);

    // bit is 0 or 1.
    let constraint_472_value = eval!(context, (sum_bit_col487) * ((sum_bit_col487) - (1)));
    acc.add_constraint(context, constraint_472_value);

    // bit is 0 or 1.
    let constraint_473_value = eval!(context, (sum_bit_col488) * ((sum_bit_col488) - (1)));
    acc.add_constraint(context, constraint_473_value);

    // bit is 0 or 1.
    let constraint_474_value = eval!(context, (sum_bit_col489) * ((sum_bit_col489) - (1)));
    acc.add_constraint(context, constraint_474_value);

    // bit is 0 or 1.
    let constraint_475_value = eval!(context, (sum_bit_col490) * ((sum_bit_col490) - (1)));
    acc.add_constraint(context, constraint_475_value);

    // bit is 0 or 1.
    let constraint_476_value = eval!(context, (sum_bit_col491) * ((sum_bit_col491) - (1)));
    acc.add_constraint(context, constraint_476_value);

    // bit is 0 or 1.
    let constraint_477_value = eval!(context, (sum_bit_col492) * ((sum_bit_col492) - (1)));
    acc.add_constraint(context, constraint_477_value);

    // bit is 0 or 1.
    let constraint_478_value = eval!(context, (sum_bit_col493) * ((sum_bit_col493) - (1)));
    acc.add_constraint(context, constraint_478_value);

    // bit is 0 or 1.
    let constraint_479_value = eval!(context, (sum_bit_col494) * ((sum_bit_col494) - (1)));
    acc.add_constraint(context, constraint_479_value);

    // bit is 0 or 1.
    let constraint_480_value =
        eval!(context, (carry_hi_bit_col495) * ((carry_hi_bit_col495) - (1)));
    acc.add_constraint(context, constraint_480_value);

    // bit is 0 or 1.
    let constraint_481_value =
        eval!(context, (carry_hi_bit_col496) * ((carry_hi_bit_col496) - (1)));
    acc.add_constraint(context, constraint_481_value);

    // bit is 0 or 1.
    let constraint_482_value =
        eval!(context, (carry_hi_bit_col497) * ((carry_hi_bit_col497) - (1)));
    acc.add_constraint(context, constraint_482_value);

    // sum high equation.
    let constraint_483_value = eval!(
        context,
        (((((((((((((((((((((((sha256_bit_col56) + ((sha256_bit_col57) * (2)))
            + ((sha256_bit_col58) * (4)))
            + ((sha256_bit_col59) * (8)))
            + ((sha256_bit_col60) * (16)))
            + ((sha256_bit_col61) * (32)))
            + ((sha256_bit_col62) * (64)))
            + ((sha256_bit_col63) * (128)))
            + ((sha256_bit_col64) * (256)))
            + ((sha256_bit_col65) * (512)))
            + ((sha256_bit_col66) * (1024)))
            + ((sha256_bit_col67) * (2048)))
            + ((sha256_bit_col68) * (4096)))
            + ((sha256_bit_col69) * (8192)))
            + ((sha256_bit_col70) * (16384)))
            + ((sha256_bit_col71) * (32768)))
            + ((((((((((((((((sha256_bit_col152)
                + ((sha256_bit_col153) * (2)))
                + ((sha256_bit_col154) * (4)))
                + ((sha256_bit_col155) * (8)))
                + ((sha256_bit_col156) * (16)))
                + ((sha256_bit_col157) * (32)))
                + ((sha256_bit_col158) * (64)))
                + ((sha256_bit_col159) * (128)))
                + ((sha256_bit_col160) * (256)))
                + ((sha256_bit_col161) * (512)))
                + ((sha256_bit_col162) * (1024)))
                + ((sha256_bit_col163) * (2048)))
                + ((sha256_bit_col164) * (4096)))
                + ((sha256_bit_col165) * (8192)))
                + ((sha256_bit_col166) * (16384)))
                + ((sha256_bit_col167) * (32768))))
            + ((((((((((((((((((((sum_bit_col409) + (sum_bit_col414))
                + (sum_bit_col393))
                - ((2)
                    * ((((sum_bit_col409) * (sum_bit_col414))
                        + ((sum_bit_col414) * (sum_bit_col393)))
                        + ((sum_bit_col393) * (sum_bit_col409)))))
                + ((((4) * (sum_bit_col409)) * (sum_bit_col414))
                    * (sum_bit_col393)))
                + ((((((sum_bit_col410) + (sum_bit_col415))
                    + (sum_bit_col394))
                    - ((2)
                        * ((((sum_bit_col410) * (sum_bit_col415))
                            + ((sum_bit_col415) * (sum_bit_col394)))
                            + ((sum_bit_col394) * (sum_bit_col410)))))
                    + ((((4) * (sum_bit_col410)) * (sum_bit_col415))
                        * (sum_bit_col394)))
                    * (2)))
                + ((((((sum_bit_col411) + (sum_bit_col416))
                    + (sum_bit_col395))
                    - ((2)
                        * ((((sum_bit_col411) * (sum_bit_col416))
                            + ((sum_bit_col416) * (sum_bit_col395)))
                            + ((sum_bit_col395) * (sum_bit_col411)))))
                    + ((((4) * (sum_bit_col411)) * (sum_bit_col416))
                        * (sum_bit_col395)))
                    * (4)))
                + ((((((sum_bit_col412) + (sum_bit_col417))
                    + (sum_bit_col396))
                    - ((2)
                        * ((((sum_bit_col412) * (sum_bit_col417))
                            + ((sum_bit_col417) * (sum_bit_col396)))
                            + ((sum_bit_col396) * (sum_bit_col412)))))
                    + ((((4) * (sum_bit_col412)) * (sum_bit_col417))
                        * (sum_bit_col396)))
                    * (8)))
                + ((((((sum_bit_col413) + (sum_bit_col418))
                    + (sum_bit_col397))
                    - ((2)
                        * ((((sum_bit_col413) * (sum_bit_col418))
                            + ((sum_bit_col418) * (sum_bit_col397)))
                            + ((sum_bit_col397) * (sum_bit_col413)))))
                    + ((((4) * (sum_bit_col413)) * (sum_bit_col418))
                        * (sum_bit_col397)))
                    * (16)))
                + ((((((sum_bit_col414) + (sum_bit_col384)) + (sum_bit_col398))
                    - ((2)
                        * ((((sum_bit_col414) * (sum_bit_col384))
                            + ((sum_bit_col384) * (sum_bit_col398)))
                            + ((sum_bit_col398) * (sum_bit_col414)))))
                    + ((((4) * (sum_bit_col414)) * (sum_bit_col384))
                        * (sum_bit_col398)))
                    * (32)))
                + ((((((sum_bit_col415) + (sum_bit_col385)) + (sum_bit_col399))
                    - ((2)
                        * ((((sum_bit_col415) * (sum_bit_col385))
                            + ((sum_bit_col385) * (sum_bit_col399)))
                            + ((sum_bit_col399) * (sum_bit_col415)))))
                    + ((((4) * (sum_bit_col415)) * (sum_bit_col385))
                        * (sum_bit_col399)))
                    * (64)))
                + ((((((sum_bit_col416) + (sum_bit_col386)) + (sum_bit_col403))
                    - ((2)
                        * ((((sum_bit_col416) * (sum_bit_col386))
                            + ((sum_bit_col386) * (sum_bit_col403)))
                            + ((sum_bit_col403) * (sum_bit_col416)))))
                    + ((((4) * (sum_bit_col416)) * (sum_bit_col386))
                        * (sum_bit_col403)))
                    * (128)))
                + ((((((sum_bit_col417) + (sum_bit_col387)) + (sum_bit_col404))
                    - ((2)
                        * ((((sum_bit_col417) * (sum_bit_col387))
                            + ((sum_bit_col387) * (sum_bit_col404)))
                            + ((sum_bit_col404) * (sum_bit_col417)))))
                    + ((((4) * (sum_bit_col417)) * (sum_bit_col387))
                        * (sum_bit_col404)))
                    * (256)))
                + ((((((sum_bit_col418) + (sum_bit_col388)) + (sum_bit_col405))
                    - ((2)
                        * ((((sum_bit_col418) * (sum_bit_col388))
                            + ((sum_bit_col388) * (sum_bit_col405)))
                            + ((sum_bit_col405) * (sum_bit_col418)))))
                    + ((((4) * (sum_bit_col418)) * (sum_bit_col388))
                        * (sum_bit_col405)))
                    * (512)))
                + ((((((sum_bit_col384) + (sum_bit_col389)) + (sum_bit_col406))
                    - ((2)
                        * ((((sum_bit_col384) * (sum_bit_col389))
                            + ((sum_bit_col389) * (sum_bit_col406)))
                            + ((sum_bit_col406) * (sum_bit_col384)))))
                    + ((((4) * (sum_bit_col384)) * (sum_bit_col389))
                        * (sum_bit_col406)))
                    * (1024)))
                + ((((((sum_bit_col385) + (sum_bit_col390)) + (sum_bit_col407))
                    - ((2)
                        * ((((sum_bit_col385) * (sum_bit_col390))
                            + ((sum_bit_col390) * (sum_bit_col407)))
                            + ((sum_bit_col407) * (sum_bit_col385)))))
                    + ((((4) * (sum_bit_col385)) * (sum_bit_col390))
                        * (sum_bit_col407)))
                    * (2048)))
                + ((((((sum_bit_col386) + (sum_bit_col391)) + (sum_bit_col408))
                    - ((2)
                        * ((((sum_bit_col386) * (sum_bit_col391))
                            + ((sum_bit_col391) * (sum_bit_col408)))
                            + ((sum_bit_col408) * (sum_bit_col386)))))
                    + ((((4) * (sum_bit_col386)) * (sum_bit_col391))
                        * (sum_bit_col408)))
                    * (4096)))
                + ((((((sum_bit_col387) + (sum_bit_col392)) + (sum_bit_col409))
                    - ((2)
                        * ((((sum_bit_col387) * (sum_bit_col392))
                            + ((sum_bit_col392) * (sum_bit_col409)))
                            + ((sum_bit_col409) * (sum_bit_col387)))))
                    + ((((4) * (sum_bit_col387)) * (sum_bit_col392)) * (sum_bit_col409)))
                    * (8192)))
                + ((((((sum_bit_col388) + (sum_bit_col393)) + (sum_bit_col410))
                    - ((2)
                        * ((((sum_bit_col388) * (sum_bit_col393))
                            + ((sum_bit_col393) * (sum_bit_col410)))
                            + ((sum_bit_col410) * (sum_bit_col388)))))
                    + ((((4) * (sum_bit_col388)) * (sum_bit_col393)) * (sum_bit_col410)))
                    * (16384)))
                + ((((((sum_bit_col389) + (sum_bit_col394)) + (sum_bit_col411))
                    - ((2)
                        * ((((sum_bit_col389) * (sum_bit_col394))
                            + ((sum_bit_col394) * (sum_bit_col411)))
                            + ((sum_bit_col411) * (sum_bit_col389)))))
                    + ((((4) * (sum_bit_col389)) * (sum_bit_col394)) * (sum_bit_col411)))
                    * (32768))))
            + (((((((((((((((((sum_bit_col251)
                + ((sum_bit_col403) * ((sum_bit_col327) - (sum_bit_col251))))
                + (((sum_bit_col252)
                    + ((sum_bit_col404)
                        * ((sum_bit_col328) - (sum_bit_col252))))
                    * (2)))
                + (((sum_bit_col253)
                    + ((sum_bit_col405)
                        * ((sum_bit_col329) - (sum_bit_col253))))
                    * (4)))
                + (((sum_bit_col254)
                    + ((sum_bit_col406)
                        * ((sum_bit_col330) - (sum_bit_col254))))
                    * (8)))
                + (((sum_bit_col255)
                    + ((sum_bit_col407) * ((sum_bit_col331) - (sum_bit_col255))))
                    * (16)))
                + (((sum_bit_col256)
                    + ((sum_bit_col408) * ((sum_bit_col332) - (sum_bit_col256))))
                    * (32)))
                + (((sum_bit_col257)
                    + ((sum_bit_col409) * ((sum_bit_col333) - (sum_bit_col257))))
                    * (64)))
                + (((sum_bit_col258)
                    + ((sum_bit_col410) * ((sum_bit_col334) - (sum_bit_col258))))
                    * (128)))
                + (((sum_bit_col259)
                    + ((sum_bit_col411) * ((sum_bit_col335) - (sum_bit_col259))))
                    * (256)))
                + (((sum_bit_col260)
                    + ((sum_bit_col412) * ((sum_bit_col336) - (sum_bit_col260))))
                    * (512)))
                + (((sum_bit_col261)
                    + ((sum_bit_col413) * ((sum_bit_col337) - (sum_bit_col261))))
                    * (1024)))
                + (((sum_bit_col262)
                    + ((sum_bit_col414) * ((sum_bit_col338) - (sum_bit_col262))))
                    * (2048)))
                + (((sum_bit_col263)
                    + ((sum_bit_col415) * ((sum_bit_col339) - (sum_bit_col263))))
                    * (4096)))
                + (((sum_bit_col264)
                    + ((sum_bit_col416) * ((sum_bit_col340) - (sum_bit_col264))))
                    * (8192)))
                + (((sum_bit_col265)
                    + ((sum_bit_col417) * ((sum_bit_col341) - (sum_bit_col265))))
                    * (16384)))
                + (((sum_bit_col266)
                    + ((sum_bit_col418) * ((sum_bit_col342) - (sum_bit_col266))))
                    * (32768))))
            + (sha256_rounds_k_hi_3))
            + (input_w_3_limb_1_col23))
            + (((carry_lo_bit_col476) + ((carry_lo_bit_col477) * (2)))
                + ((carry_lo_bit_col478) * (4))))
            - ((((((((((((((((sum_bit_col479) + ((sum_bit_col480) * (2)))
                + ((sum_bit_col481) * (4)))
                + ((sum_bit_col482) * (8)))
                + ((sum_bit_col483) * (16)))
                + ((sum_bit_col484) * (32)))
                + ((sum_bit_col485) * (64)))
                + ((sum_bit_col486) * (128)))
                + ((sum_bit_col487) * (256)))
                + ((sum_bit_col488) * (512)))
                + ((sum_bit_col489) * (1024)))
                + ((sum_bit_col490) * (2048)))
                + ((sum_bit_col491) * (4096)))
                + ((sum_bit_col492) * (8192)))
                + ((sum_bit_col493) * (16384)))
                + ((sum_bit_col494) * (32768))))
            - ((65536)
                * (((carry_hi_bit_col495) + ((carry_hi_bit_col496) * (2)))
                    + ((carry_hi_bit_col497) * (4))))
    );
    acc.add_constraint(context, constraint_483_value);

    // bit is 0 or 1.
    let constraint_484_value = eval!(context, (sum_bit_col498) * ((sum_bit_col498) - (1)));
    acc.add_constraint(context, constraint_484_value);

    // bit is 0 or 1.
    let constraint_485_value = eval!(context, (sum_bit_col499) * ((sum_bit_col499) - (1)));
    acc.add_constraint(context, constraint_485_value);

    // bit is 0 or 1.
    let constraint_486_value = eval!(context, (sum_bit_col500) * ((sum_bit_col500) - (1)));
    acc.add_constraint(context, constraint_486_value);

    // bit is 0 or 1.
    let constraint_487_value = eval!(context, (sum_bit_col501) * ((sum_bit_col501) - (1)));
    acc.add_constraint(context, constraint_487_value);

    // bit is 0 or 1.
    let constraint_488_value = eval!(context, (sum_bit_col502) * ((sum_bit_col502) - (1)));
    acc.add_constraint(context, constraint_488_value);

    // bit is 0 or 1.
    let constraint_489_value = eval!(context, (sum_bit_col503) * ((sum_bit_col503) - (1)));
    acc.add_constraint(context, constraint_489_value);

    // bit is 0 or 1.
    let constraint_490_value = eval!(context, (sum_bit_col504) * ((sum_bit_col504) - (1)));
    acc.add_constraint(context, constraint_490_value);

    // bit is 0 or 1.
    let constraint_491_value = eval!(context, (sum_bit_col505) * ((sum_bit_col505) - (1)));
    acc.add_constraint(context, constraint_491_value);

    // bit is 0 or 1.
    let constraint_492_value = eval!(context, (sum_bit_col506) * ((sum_bit_col506) - (1)));
    acc.add_constraint(context, constraint_492_value);

    // bit is 0 or 1.
    let constraint_493_value = eval!(context, (sum_bit_col507) * ((sum_bit_col507) - (1)));
    acc.add_constraint(context, constraint_493_value);

    // bit is 0 or 1.
    let constraint_494_value = eval!(context, (sum_bit_col508) * ((sum_bit_col508) - (1)));
    acc.add_constraint(context, constraint_494_value);

    // bit is 0 or 1.
    let constraint_495_value = eval!(context, (sum_bit_col509) * ((sum_bit_col509) - (1)));
    acc.add_constraint(context, constraint_495_value);

    // bit is 0 or 1.
    let constraint_496_value = eval!(context, (sum_bit_col510) * ((sum_bit_col510) - (1)));
    acc.add_constraint(context, constraint_496_value);

    // bit is 0 or 1.
    let constraint_497_value = eval!(context, (sum_bit_col511) * ((sum_bit_col511) - (1)));
    acc.add_constraint(context, constraint_497_value);

    // bit is 0 or 1.
    let constraint_498_value = eval!(context, (sum_bit_col512) * ((sum_bit_col512) - (1)));
    acc.add_constraint(context, constraint_498_value);

    // bit is 0 or 1.
    let constraint_499_value = eval!(context, (sum_bit_col513) * ((sum_bit_col513) - (1)));
    acc.add_constraint(context, constraint_499_value);

    // bit is 0 or 1.
    let constraint_500_value =
        eval!(context, (carry_lo_bit_col514) * ((carry_lo_bit_col514) - (1)));
    acc.add_constraint(context, constraint_500_value);

    // bit is 0 or 1.
    let constraint_501_value =
        eval!(context, (carry_lo_bit_col515) * ((carry_lo_bit_col515) - (1)));
    acc.add_constraint(context, constraint_501_value);

    // bit is 0 or 1.
    let constraint_502_value =
        eval!(context, (carry_lo_bit_col516) * ((carry_lo_bit_col516) - (1)));
    acc.add_constraint(context, constraint_502_value);

    // sum low equation.
    let constraint_503_value = eval!(
        context,
        (((((((((((((((((((((((sha256_bit_col136)
            + ((sha256_bit_col137) * (2)))
            + ((sha256_bit_col138) * (4)))
            + ((sha256_bit_col139) * (8)))
            + ((sha256_bit_col140) * (16)))
            + ((sha256_bit_col141) * (32)))
            + ((sha256_bit_col142) * (64)))
            + ((sha256_bit_col143) * (128)))
            + ((sha256_bit_col144) * (256)))
            + ((sha256_bit_col145) * (512)))
            + ((sha256_bit_col146) * (1024)))
            + ((sha256_bit_col147) * (2048)))
            + ((sha256_bit_col148) * (4096)))
            + ((sha256_bit_col149) * (8192)))
            + ((sha256_bit_col150) * (16384)))
            + ((sha256_bit_col151) * (32768)))
            + ((((((((((((((((((((sum_bit_col390) + (sum_bit_col395))
                + (sum_bit_col412))
                - ((2)
                    * ((((sum_bit_col390) * (sum_bit_col395))
                        + ((sum_bit_col395) * (sum_bit_col412)))
                        + ((sum_bit_col412) * (sum_bit_col390)))))
                + ((((4) * (sum_bit_col390)) * (sum_bit_col395))
                    * (sum_bit_col412)))
                + ((((((sum_bit_col391) + (sum_bit_col396))
                    + (sum_bit_col413))
                    - ((2)
                        * ((((sum_bit_col391) * (sum_bit_col396))
                            + ((sum_bit_col396) * (sum_bit_col413)))
                            + ((sum_bit_col413) * (sum_bit_col391)))))
                    + ((((4) * (sum_bit_col391)) * (sum_bit_col396))
                        * (sum_bit_col413)))
                    * (2)))
                + ((((((sum_bit_col392) + (sum_bit_col397))
                    + (sum_bit_col414))
                    - ((2)
                        * ((((sum_bit_col392) * (sum_bit_col397))
                            + ((sum_bit_col397) * (sum_bit_col414)))
                            + ((sum_bit_col414) * (sum_bit_col392)))))
                    + ((((4) * (sum_bit_col392)) * (sum_bit_col397))
                        * (sum_bit_col414)))
                    * (4)))
                + ((((((sum_bit_col393) + (sum_bit_col398))
                    + (sum_bit_col415))
                    - ((2)
                        * ((((sum_bit_col393) * (sum_bit_col398))
                            + ((sum_bit_col398) * (sum_bit_col415)))
                            + ((sum_bit_col415) * (sum_bit_col393)))))
                    + ((((4) * (sum_bit_col393)) * (sum_bit_col398))
                        * (sum_bit_col415)))
                    * (8)))
                + ((((((sum_bit_col394) + (sum_bit_col399))
                    + (sum_bit_col416))
                    - ((2)
                        * ((((sum_bit_col394) * (sum_bit_col399))
                            + ((sum_bit_col399) * (sum_bit_col416)))
                            + ((sum_bit_col416) * (sum_bit_col394)))))
                    + ((((4) * (sum_bit_col394)) * (sum_bit_col399))
                        * (sum_bit_col416)))
                    * (16)))
                + ((((((sum_bit_col395) + (sum_bit_col403))
                    + (sum_bit_col417))
                    - ((2)
                        * ((((sum_bit_col395) * (sum_bit_col403))
                            + ((sum_bit_col403) * (sum_bit_col417)))
                            + ((sum_bit_col417) * (sum_bit_col395)))))
                    + ((((4) * (sum_bit_col395)) * (sum_bit_col403))
                        * (sum_bit_col417)))
                    * (32)))
                + ((((((sum_bit_col396) + (sum_bit_col404)) + (sum_bit_col418))
                    - ((2)
                        * ((((sum_bit_col396) * (sum_bit_col404))
                            + ((sum_bit_col404) * (sum_bit_col418)))
                            + ((sum_bit_col418) * (sum_bit_col396)))))
                    + ((((4) * (sum_bit_col396)) * (sum_bit_col404))
                        * (sum_bit_col418)))
                    * (64)))
                + ((((((sum_bit_col397) + (sum_bit_col405)) + (sum_bit_col384))
                    - ((2)
                        * ((((sum_bit_col397) * (sum_bit_col405))
                            + ((sum_bit_col405) * (sum_bit_col384)))
                            + ((sum_bit_col384) * (sum_bit_col397)))))
                    + ((((4) * (sum_bit_col397)) * (sum_bit_col405))
                        * (sum_bit_col384)))
                    * (128)))
                + ((((((sum_bit_col398) + (sum_bit_col406)) + (sum_bit_col385))
                    - ((2)
                        * ((((sum_bit_col398) * (sum_bit_col406))
                            + ((sum_bit_col406) * (sum_bit_col385)))
                            + ((sum_bit_col385) * (sum_bit_col398)))))
                    + ((((4) * (sum_bit_col398)) * (sum_bit_col406))
                        * (sum_bit_col385)))
                    * (256)))
                + ((((((sum_bit_col399) + (sum_bit_col407)) + (sum_bit_col386))
                    - ((2)
                        * ((((sum_bit_col399) * (sum_bit_col407))
                            + ((sum_bit_col407) * (sum_bit_col386)))
                            + ((sum_bit_col386) * (sum_bit_col399)))))
                    + ((((4) * (sum_bit_col399)) * (sum_bit_col407))
                        * (sum_bit_col386)))
                    * (512)))
                + ((((((sum_bit_col403) + (sum_bit_col408)) + (sum_bit_col387))
                    - ((2)
                        * ((((sum_bit_col403) * (sum_bit_col408))
                            + ((sum_bit_col408) * (sum_bit_col387)))
                            + ((sum_bit_col387) * (sum_bit_col403)))))
                    + ((((4) * (sum_bit_col403)) * (sum_bit_col408))
                        * (sum_bit_col387)))
                    * (1024)))
                + ((((((sum_bit_col404) + (sum_bit_col409)) + (sum_bit_col388))
                    - ((2)
                        * ((((sum_bit_col404) * (sum_bit_col409))
                            + ((sum_bit_col409) * (sum_bit_col388)))
                            + ((sum_bit_col388) * (sum_bit_col404)))))
                    + ((((4) * (sum_bit_col404)) * (sum_bit_col409))
                        * (sum_bit_col388)))
                    * (2048)))
                + ((((((sum_bit_col405) + (sum_bit_col410)) + (sum_bit_col389))
                    - ((2)
                        * ((((sum_bit_col405) * (sum_bit_col410))
                            + ((sum_bit_col410) * (sum_bit_col389)))
                            + ((sum_bit_col389) * (sum_bit_col405)))))
                    + ((((4) * (sum_bit_col405)) * (sum_bit_col410))
                        * (sum_bit_col389)))
                    * (4096)))
                + ((((((sum_bit_col406) + (sum_bit_col411)) + (sum_bit_col390))
                    - ((2)
                        * ((((sum_bit_col406) * (sum_bit_col411))
                            + ((sum_bit_col411) * (sum_bit_col390)))
                            + ((sum_bit_col390) * (sum_bit_col406)))))
                    + ((((4) * (sum_bit_col406)) * (sum_bit_col411))
                        * (sum_bit_col390)))
                    * (8192)))
                + ((((((sum_bit_col407) + (sum_bit_col412)) + (sum_bit_col391))
                    - ((2)
                        * ((((sum_bit_col407) * (sum_bit_col412))
                            + ((sum_bit_col412) * (sum_bit_col391)))
                            + ((sum_bit_col391) * (sum_bit_col407)))))
                    + ((((4) * (sum_bit_col407)) * (sum_bit_col412)) * (sum_bit_col391)))
                    * (16384)))
                + ((((((sum_bit_col408) + (sum_bit_col413)) + (sum_bit_col392))
                    - ((2)
                        * ((((sum_bit_col408) * (sum_bit_col413))
                            + ((sum_bit_col413) * (sum_bit_col392)))
                            + ((sum_bit_col392) * (sum_bit_col408)))))
                    + ((((4) * (sum_bit_col408)) * (sum_bit_col413)) * (sum_bit_col392)))
                    * (32768))))
            + (((((((((((((((((sum_bit_col232)
                + ((sum_bit_col384) * ((sum_bit_col308) - (sum_bit_col232))))
                + (((sum_bit_col233)
                    + ((sum_bit_col385)
                        * ((sum_bit_col309) - (sum_bit_col233))))
                    * (2)))
                + (((sum_bit_col234)
                    + ((sum_bit_col386)
                        * ((sum_bit_col310) - (sum_bit_col234))))
                    * (4)))
                + (((sum_bit_col235)
                    + ((sum_bit_col387)
                        * ((sum_bit_col311) - (sum_bit_col235))))
                    * (8)))
                + (((sum_bit_col236)
                    + ((sum_bit_col388)
                        * ((sum_bit_col312) - (sum_bit_col236))))
                    * (16)))
                + (((sum_bit_col237)
                    + ((sum_bit_col389) * ((sum_bit_col313) - (sum_bit_col237))))
                    * (32)))
                + (((sum_bit_col238)
                    + ((sum_bit_col390) * ((sum_bit_col314) - (sum_bit_col238))))
                    * (64)))
                + (((sum_bit_col239)
                    + ((sum_bit_col391) * ((sum_bit_col315) - (sum_bit_col239))))
                    * (128)))
                + (((sum_bit_col240)
                    + ((sum_bit_col392) * ((sum_bit_col316) - (sum_bit_col240))))
                    * (256)))
                + (((sum_bit_col241)
                    + ((sum_bit_col393) * ((sum_bit_col317) - (sum_bit_col241))))
                    * (512)))
                + (((sum_bit_col242)
                    + ((sum_bit_col394) * ((sum_bit_col318) - (sum_bit_col242))))
                    * (1024)))
                + (((sum_bit_col243)
                    + ((sum_bit_col395) * ((sum_bit_col319) - (sum_bit_col243))))
                    * (2048)))
                + (((sum_bit_col244)
                    + ((sum_bit_col396) * ((sum_bit_col320) - (sum_bit_col244))))
                    * (4096)))
                + (((sum_bit_col245)
                    + ((sum_bit_col397) * ((sum_bit_col321) - (sum_bit_col245))))
                    * (8192)))
                + (((sum_bit_col246)
                    + ((sum_bit_col398) * ((sum_bit_col322) - (sum_bit_col246))))
                    * (16384)))
                + (((sum_bit_col247)
                    + ((sum_bit_col399) * ((sum_bit_col323) - (sum_bit_col247))))
                    * (32768))))
            + (sha256_rounds_k_lo_3))
            + (input_w_3_limb_0_col22))
            + ((((((((((((((((((((sum_bit_col424) + (sum_bit_col435))
                + (sum_bit_col447))
                - ((2)
                    * ((((sum_bit_col424) * (sum_bit_col435))
                        + ((sum_bit_col435) * (sum_bit_col447)))
                        + ((sum_bit_col447) * (sum_bit_col424)))))
                + ((((4) * (sum_bit_col424)) * (sum_bit_col435))
                    * (sum_bit_col447)))
                + ((((((sum_bit_col425) + (sum_bit_col436))
                    + (sum_bit_col448))
                    - ((2)
                        * ((((sum_bit_col425) * (sum_bit_col436))
                            + ((sum_bit_col436) * (sum_bit_col448)))
                            + ((sum_bit_col448) * (sum_bit_col425)))))
                    + ((((4) * (sum_bit_col425)) * (sum_bit_col436))
                        * (sum_bit_col448)))
                    * (2)))
                + ((((((sum_bit_col426) + (sum_bit_col437)) + (sum_bit_col449))
                    - ((2)
                        * ((((sum_bit_col426) * (sum_bit_col437))
                            + ((sum_bit_col437) * (sum_bit_col449)))
                            + ((sum_bit_col449) * (sum_bit_col426)))))
                    + ((((4) * (sum_bit_col426)) * (sum_bit_col437))
                        * (sum_bit_col449)))
                    * (4)))
                + ((((((sum_bit_col427) + (sum_bit_col441)) + (sum_bit_col450))
                    - ((2)
                        * ((((sum_bit_col427) * (sum_bit_col441))
                            + ((sum_bit_col441) * (sum_bit_col450)))
                            + ((sum_bit_col450) * (sum_bit_col427)))))
                    + ((((4) * (sum_bit_col427)) * (sum_bit_col441))
                        * (sum_bit_col450)))
                    * (8)))
                + ((((((sum_bit_col428) + (sum_bit_col442)) + (sum_bit_col451))
                    - ((2)
                        * ((((sum_bit_col428) * (sum_bit_col442))
                            + ((sum_bit_col442) * (sum_bit_col451)))
                            + ((sum_bit_col451) * (sum_bit_col428)))))
                    + ((((4) * (sum_bit_col428)) * (sum_bit_col442))
                        * (sum_bit_col451)))
                    * (16)))
                + ((((((sum_bit_col429) + (sum_bit_col443)) + (sum_bit_col452))
                    - ((2)
                        * ((((sum_bit_col429) * (sum_bit_col443))
                            + ((sum_bit_col443) * (sum_bit_col452)))
                            + ((sum_bit_col452) * (sum_bit_col429)))))
                    + ((((4) * (sum_bit_col429)) * (sum_bit_col443))
                        * (sum_bit_col452)))
                    * (32)))
                + ((((((sum_bit_col430) + (sum_bit_col444)) + (sum_bit_col453))
                    - ((2)
                        * ((((sum_bit_col430) * (sum_bit_col444))
                            + ((sum_bit_col444) * (sum_bit_col453)))
                            + ((sum_bit_col453) * (sum_bit_col430)))))
                    + ((((4) * (sum_bit_col430)) * (sum_bit_col444))
                        * (sum_bit_col453)))
                    * (64)))
                + ((((((sum_bit_col431) + (sum_bit_col445)) + (sum_bit_col454))
                    - ((2)
                        * ((((sum_bit_col431) * (sum_bit_col445))
                            + ((sum_bit_col445) * (sum_bit_col454)))
                            + ((sum_bit_col454) * (sum_bit_col431)))))
                    + ((((4) * (sum_bit_col431)) * (sum_bit_col445))
                        * (sum_bit_col454)))
                    * (128)))
                + ((((((sum_bit_col432) + (sum_bit_col446)) + (sum_bit_col455))
                    - ((2)
                        * ((((sum_bit_col432) * (sum_bit_col446))
                            + ((sum_bit_col446) * (sum_bit_col455)))
                            + ((sum_bit_col455) * (sum_bit_col432)))))
                    + ((((4) * (sum_bit_col432)) * (sum_bit_col446))
                        * (sum_bit_col455)))
                    * (256)))
                + ((((((sum_bit_col433) + (sum_bit_col447)) + (sum_bit_col456))
                    - ((2)
                        * ((((sum_bit_col433) * (sum_bit_col447))
                            + ((sum_bit_col447) * (sum_bit_col456)))
                            + ((sum_bit_col456) * (sum_bit_col433)))))
                    + ((((4) * (sum_bit_col433)) * (sum_bit_col447))
                        * (sum_bit_col456)))
                    * (512)))
                + ((((((sum_bit_col434) + (sum_bit_col448)) + (sum_bit_col422))
                    - ((2)
                        * ((((sum_bit_col434) * (sum_bit_col448))
                            + ((sum_bit_col448) * (sum_bit_col422)))
                            + ((sum_bit_col422) * (sum_bit_col434)))))
                    + ((((4) * (sum_bit_col434)) * (sum_bit_col448)) * (sum_bit_col422)))
                    * (1024)))
                + ((((((sum_bit_col435) + (sum_bit_col449)) + (sum_bit_col423))
                    - ((2)
                        * ((((sum_bit_col435) * (sum_bit_col449))
                            + ((sum_bit_col449) * (sum_bit_col423)))
                            + ((sum_bit_col423) * (sum_bit_col435)))))
                    + ((((4) * (sum_bit_col435)) * (sum_bit_col449)) * (sum_bit_col423)))
                    * (2048)))
                + ((((((sum_bit_col436) + (sum_bit_col450)) + (sum_bit_col424))
                    - ((2)
                        * ((((sum_bit_col436) * (sum_bit_col450))
                            + ((sum_bit_col450) * (sum_bit_col424)))
                            + ((sum_bit_col424) * (sum_bit_col436)))))
                    + ((((4) * (sum_bit_col436)) * (sum_bit_col450)) * (sum_bit_col424)))
                    * (4096)))
                + ((((((sum_bit_col437) + (sum_bit_col451)) + (sum_bit_col425))
                    - ((2)
                        * ((((sum_bit_col437) * (sum_bit_col451))
                            + ((sum_bit_col451) * (sum_bit_col425)))
                            + ((sum_bit_col425) * (sum_bit_col437)))))
                    + ((((4) * (sum_bit_col437)) * (sum_bit_col451)) * (sum_bit_col425)))
                    * (8192)))
                + ((((((sum_bit_col441) + (sum_bit_col452)) + (sum_bit_col426))
                    - ((2)
                        * ((((sum_bit_col441) * (sum_bit_col452))
                            + ((sum_bit_col452) * (sum_bit_col426)))
                            + ((sum_bit_col426) * (sum_bit_col441)))))
                    + ((((4) * (sum_bit_col441)) * (sum_bit_col452)) * (sum_bit_col426)))
                    * (16384)))
                + ((((((sum_bit_col442) + (sum_bit_col453)) + (sum_bit_col427))
                    - ((2)
                        * ((((sum_bit_col442) * (sum_bit_col453))
                            + ((sum_bit_col453) * (sum_bit_col427)))
                            + ((sum_bit_col427) * (sum_bit_col442)))))
                    + ((((4) * (sum_bit_col442)) * (sum_bit_col453)) * (sum_bit_col427)))
                    * (32768))))
            + ((((((((((((((((((((sum_bit_col422) * (sum_bit_col346))
                + ((sum_bit_col346) * (sum_bit_col270)))
                + ((sum_bit_col270) * (sum_bit_col422)))
                - ((((2) * (sum_bit_col422)) * (sum_bit_col346))
                    * (sum_bit_col270)))
                + ((((((sum_bit_col423) * (sum_bit_col347))
                    + ((sum_bit_col347) * (sum_bit_col271)))
                    + ((sum_bit_col271) * (sum_bit_col423)))
                    - ((((2) * (sum_bit_col423)) * (sum_bit_col347))
                        * (sum_bit_col271)))
                    * (2)))
                + ((((((sum_bit_col424) * (sum_bit_col348))
                    + ((sum_bit_col348) * (sum_bit_col272)))
                    + ((sum_bit_col272) * (sum_bit_col424)))
                    - ((((2) * (sum_bit_col424)) * (sum_bit_col348))
                        * (sum_bit_col272)))
                    * (4)))
                + ((((((sum_bit_col425) * (sum_bit_col349))
                    + ((sum_bit_col349) * (sum_bit_col273)))
                    + ((sum_bit_col273) * (sum_bit_col425)))
                    - ((((2) * (sum_bit_col425)) * (sum_bit_col349))
                        * (sum_bit_col273)))
                    * (8)))
                + ((((((sum_bit_col426) * (sum_bit_col350))
                    + ((sum_bit_col350) * (sum_bit_col274)))
                    + ((sum_bit_col274) * (sum_bit_col426)))
                    - ((((2) * (sum_bit_col426)) * (sum_bit_col350))
                        * (sum_bit_col274)))
                    * (16)))
                + ((((((sum_bit_col427) * (sum_bit_col351))
                    + ((sum_bit_col351) * (sum_bit_col275)))
                    + ((sum_bit_col275) * (sum_bit_col427)))
                    - ((((2) * (sum_bit_col427)) * (sum_bit_col351))
                        * (sum_bit_col275)))
                    * (32)))
                + ((((((sum_bit_col428) * (sum_bit_col352))
                    + ((sum_bit_col352) * (sum_bit_col276)))
                    + ((sum_bit_col276) * (sum_bit_col428)))
                    - ((((2) * (sum_bit_col428)) * (sum_bit_col352))
                        * (sum_bit_col276)))
                    * (64)))
                + ((((((sum_bit_col429) * (sum_bit_col353))
                    + ((sum_bit_col353) * (sum_bit_col277)))
                    + ((sum_bit_col277) * (sum_bit_col429)))
                    - ((((2) * (sum_bit_col429)) * (sum_bit_col353))
                        * (sum_bit_col277)))
                    * (128)))
                + ((((((sum_bit_col430) * (sum_bit_col354))
                    + ((sum_bit_col354) * (sum_bit_col278)))
                    + ((sum_bit_col278) * (sum_bit_col430)))
                    - ((((2) * (sum_bit_col430)) * (sum_bit_col354))
                        * (sum_bit_col278)))
                    * (256)))
                + ((((((sum_bit_col431) * (sum_bit_col355))
                    + ((sum_bit_col355) * (sum_bit_col279)))
                    + ((sum_bit_col279) * (sum_bit_col431)))
                    - ((((2) * (sum_bit_col431)) * (sum_bit_col355)) * (sum_bit_col279)))
                    * (512)))
                + ((((((sum_bit_col432) * (sum_bit_col356))
                    + ((sum_bit_col356) * (sum_bit_col280)))
                    + ((sum_bit_col280) * (sum_bit_col432)))
                    - ((((2) * (sum_bit_col432)) * (sum_bit_col356)) * (sum_bit_col280)))
                    * (1024)))
                + ((((((sum_bit_col433) * (sum_bit_col357))
                    + ((sum_bit_col357) * (sum_bit_col281)))
                    + ((sum_bit_col281) * (sum_bit_col433)))
                    - ((((2) * (sum_bit_col433)) * (sum_bit_col357)) * (sum_bit_col281)))
                    * (2048)))
                + ((((((sum_bit_col434) * (sum_bit_col358))
                    + ((sum_bit_col358) * (sum_bit_col282)))
                    + ((sum_bit_col282) * (sum_bit_col434)))
                    - ((((2) * (sum_bit_col434)) * (sum_bit_col358)) * (sum_bit_col282)))
                    * (4096)))
                + ((((((sum_bit_col435) * (sum_bit_col359))
                    + ((sum_bit_col359) * (sum_bit_col283)))
                    + ((sum_bit_col283) * (sum_bit_col435)))
                    - ((((2) * (sum_bit_col435)) * (sum_bit_col359)) * (sum_bit_col283)))
                    * (8192)))
                + ((((((sum_bit_col436) * (sum_bit_col360))
                    + ((sum_bit_col360) * (sum_bit_col284)))
                    + ((sum_bit_col284) * (sum_bit_col436)))
                    - ((((2) * (sum_bit_col436)) * (sum_bit_col360)) * (sum_bit_col284)))
                    * (16384)))
                + ((((((sum_bit_col437) * (sum_bit_col361))
                    + ((sum_bit_col361) * (sum_bit_col285)))
                    + ((sum_bit_col285) * (sum_bit_col437)))
                    - ((((2) * (sum_bit_col437)) * (sum_bit_col361)) * (sum_bit_col285)))
                    * (32768))))
            - ((((((((((((((((sum_bit_col498) + ((sum_bit_col499) * (2)))
                + ((sum_bit_col500) * (4)))
                + ((sum_bit_col501) * (8)))
                + ((sum_bit_col502) * (16)))
                + ((sum_bit_col503) * (32)))
                + ((sum_bit_col504) * (64)))
                + ((sum_bit_col505) * (128)))
                + ((sum_bit_col506) * (256)))
                + ((sum_bit_col507) * (512)))
                + ((sum_bit_col508) * (1024)))
                + ((sum_bit_col509) * (2048)))
                + ((sum_bit_col510) * (4096)))
                + ((sum_bit_col511) * (8192)))
                + ((sum_bit_col512) * (16384)))
                + ((sum_bit_col513) * (32768))))
            - ((65536)
                * (((carry_lo_bit_col514) + ((carry_lo_bit_col515) * (2)))
                    + ((carry_lo_bit_col516) * (4))))
    );
    acc.add_constraint(context, constraint_503_value);

    // bit is 0 or 1.
    let constraint_504_value = eval!(context, (sum_bit_col517) * ((sum_bit_col517) - (1)));
    acc.add_constraint(context, constraint_504_value);

    // bit is 0 or 1.
    let constraint_505_value = eval!(context, (sum_bit_col518) * ((sum_bit_col518) - (1)));
    acc.add_constraint(context, constraint_505_value);

    // bit is 0 or 1.
    let constraint_506_value = eval!(context, (sum_bit_col519) * ((sum_bit_col519) - (1)));
    acc.add_constraint(context, constraint_506_value);

    // bit is 0 or 1.
    let constraint_507_value = eval!(context, (sum_bit_col520) * ((sum_bit_col520) - (1)));
    acc.add_constraint(context, constraint_507_value);

    // bit is 0 or 1.
    let constraint_508_value = eval!(context, (sum_bit_col521) * ((sum_bit_col521) - (1)));
    acc.add_constraint(context, constraint_508_value);

    // bit is 0 or 1.
    let constraint_509_value = eval!(context, (sum_bit_col522) * ((sum_bit_col522) - (1)));
    acc.add_constraint(context, constraint_509_value);

    // bit is 0 or 1.
    let constraint_510_value = eval!(context, (sum_bit_col523) * ((sum_bit_col523) - (1)));
    acc.add_constraint(context, constraint_510_value);

    // bit is 0 or 1.
    let constraint_511_value = eval!(context, (sum_bit_col524) * ((sum_bit_col524) - (1)));
    acc.add_constraint(context, constraint_511_value);

    // bit is 0 or 1.
    let constraint_512_value = eval!(context, (sum_bit_col525) * ((sum_bit_col525) - (1)));
    acc.add_constraint(context, constraint_512_value);

    // bit is 0 or 1.
    let constraint_513_value = eval!(context, (sum_bit_col526) * ((sum_bit_col526) - (1)));
    acc.add_constraint(context, constraint_513_value);

    // bit is 0 or 1.
    let constraint_514_value = eval!(context, (sum_bit_col527) * ((sum_bit_col527) - (1)));
    acc.add_constraint(context, constraint_514_value);

    // bit is 0 or 1.
    let constraint_515_value = eval!(context, (sum_bit_col528) * ((sum_bit_col528) - (1)));
    acc.add_constraint(context, constraint_515_value);

    // bit is 0 or 1.
    let constraint_516_value = eval!(context, (sum_bit_col529) * ((sum_bit_col529) - (1)));
    acc.add_constraint(context, constraint_516_value);

    // bit is 0 or 1.
    let constraint_517_value = eval!(context, (sum_bit_col530) * ((sum_bit_col530) - (1)));
    acc.add_constraint(context, constraint_517_value);

    // bit is 0 or 1.
    let constraint_518_value = eval!(context, (sum_bit_col531) * ((sum_bit_col531) - (1)));
    acc.add_constraint(context, constraint_518_value);

    // bit is 0 or 1.
    let constraint_519_value = eval!(context, (sum_bit_col532) * ((sum_bit_col532) - (1)));
    acc.add_constraint(context, constraint_519_value);

    // bit is 0 or 1.
    let constraint_520_value =
        eval!(context, (carry_hi_bit_col533) * ((carry_hi_bit_col533) - (1)));
    acc.add_constraint(context, constraint_520_value);

    // bit is 0 or 1.
    let constraint_521_value =
        eval!(context, (carry_hi_bit_col534) * ((carry_hi_bit_col534) - (1)));
    acc.add_constraint(context, constraint_521_value);

    // bit is 0 or 1.
    let constraint_522_value =
        eval!(context, (carry_hi_bit_col535) * ((carry_hi_bit_col535) - (1)));
    acc.add_constraint(context, constraint_522_value);

    // sum high equation.
    let constraint_523_value = eval!(
        context,
        ((((((((((((((((((((((((sha256_bit_col152)
            + ((sha256_bit_col153) * (2)))
            + ((sha256_bit_col154) * (4)))
            + ((sha256_bit_col155) * (8)))
            + ((sha256_bit_col156) * (16)))
            + ((sha256_bit_col157) * (32)))
            + ((sha256_bit_col158) * (64)))
            + ((sha256_bit_col159) * (128)))
            + ((sha256_bit_col160) * (256)))
            + ((sha256_bit_col161) * (512)))
            + ((sha256_bit_col162) * (1024)))
            + ((sha256_bit_col163) * (2048)))
            + ((sha256_bit_col164) * (4096)))
            + ((sha256_bit_col165) * (8192)))
            + ((sha256_bit_col166) * (16384)))
            + ((sha256_bit_col167) * (32768)))
            + ((((((((((((((((((((sum_bit_col409) + (sum_bit_col414))
                + (sum_bit_col393))
                - ((2)
                    * ((((sum_bit_col409) * (sum_bit_col414))
                        + ((sum_bit_col414) * (sum_bit_col393)))
                        + ((sum_bit_col393) * (sum_bit_col409)))))
                + ((((4) * (sum_bit_col409)) * (sum_bit_col414))
                    * (sum_bit_col393)))
                + ((((((sum_bit_col410) + (sum_bit_col415))
                    + (sum_bit_col394))
                    - ((2)
                        * ((((sum_bit_col410) * (sum_bit_col415))
                            + ((sum_bit_col415) * (sum_bit_col394)))
                            + ((sum_bit_col394) * (sum_bit_col410)))))
                    + ((((4) * (sum_bit_col410)) * (sum_bit_col415))
                        * (sum_bit_col394)))
                    * (2)))
                + ((((((sum_bit_col411) + (sum_bit_col416))
                    + (sum_bit_col395))
                    - ((2)
                        * ((((sum_bit_col411) * (sum_bit_col416))
                            + ((sum_bit_col416) * (sum_bit_col395)))
                            + ((sum_bit_col395) * (sum_bit_col411)))))
                    + ((((4) * (sum_bit_col411)) * (sum_bit_col416))
                        * (sum_bit_col395)))
                    * (4)))
                + ((((((sum_bit_col412) + (sum_bit_col417))
                    + (sum_bit_col396))
                    - ((2)
                        * ((((sum_bit_col412) * (sum_bit_col417))
                            + ((sum_bit_col417) * (sum_bit_col396)))
                            + ((sum_bit_col396) * (sum_bit_col412)))))
                    + ((((4) * (sum_bit_col412)) * (sum_bit_col417))
                        * (sum_bit_col396)))
                    * (8)))
                + ((((((sum_bit_col413) + (sum_bit_col418))
                    + (sum_bit_col397))
                    - ((2)
                        * ((((sum_bit_col413) * (sum_bit_col418))
                            + ((sum_bit_col418) * (sum_bit_col397)))
                            + ((sum_bit_col397) * (sum_bit_col413)))))
                    + ((((4) * (sum_bit_col413)) * (sum_bit_col418))
                        * (sum_bit_col397)))
                    * (16)))
                + ((((((sum_bit_col414) + (sum_bit_col384))
                    + (sum_bit_col398))
                    - ((2)
                        * ((((sum_bit_col414) * (sum_bit_col384))
                            + ((sum_bit_col384) * (sum_bit_col398)))
                            + ((sum_bit_col398) * (sum_bit_col414)))))
                    + ((((4) * (sum_bit_col414)) * (sum_bit_col384))
                        * (sum_bit_col398)))
                    * (32)))
                + ((((((sum_bit_col415) + (sum_bit_col385))
                    + (sum_bit_col399))
                    - ((2)
                        * ((((sum_bit_col415) * (sum_bit_col385))
                            + ((sum_bit_col385) * (sum_bit_col399)))
                            + ((sum_bit_col399) * (sum_bit_col415)))))
                    + ((((4) * (sum_bit_col415)) * (sum_bit_col385))
                        * (sum_bit_col399)))
                    * (64)))
                + ((((((sum_bit_col416) + (sum_bit_col386)) + (sum_bit_col403))
                    - ((2)
                        * ((((sum_bit_col416) * (sum_bit_col386))
                            + ((sum_bit_col386) * (sum_bit_col403)))
                            + ((sum_bit_col403) * (sum_bit_col416)))))
                    + ((((4) * (sum_bit_col416)) * (sum_bit_col386))
                        * (sum_bit_col403)))
                    * (128)))
                + ((((((sum_bit_col417) + (sum_bit_col387)) + (sum_bit_col404))
                    - ((2)
                        * ((((sum_bit_col417) * (sum_bit_col387))
                            + ((sum_bit_col387) * (sum_bit_col404)))
                            + ((sum_bit_col404) * (sum_bit_col417)))))
                    + ((((4) * (sum_bit_col417)) * (sum_bit_col387))
                        * (sum_bit_col404)))
                    * (256)))
                + ((((((sum_bit_col418) + (sum_bit_col388)) + (sum_bit_col405))
                    - ((2)
                        * ((((sum_bit_col418) * (sum_bit_col388))
                            + ((sum_bit_col388) * (sum_bit_col405)))
                            + ((sum_bit_col405) * (sum_bit_col418)))))
                    + ((((4) * (sum_bit_col418)) * (sum_bit_col388))
                        * (sum_bit_col405)))
                    * (512)))
                + ((((((sum_bit_col384) + (sum_bit_col389)) + (sum_bit_col406))
                    - ((2)
                        * ((((sum_bit_col384) * (sum_bit_col389))
                            + ((sum_bit_col389) * (sum_bit_col406)))
                            + ((sum_bit_col406) * (sum_bit_col384)))))
                    + ((((4) * (sum_bit_col384)) * (sum_bit_col389))
                        * (sum_bit_col406)))
                    * (1024)))
                + ((((((sum_bit_col385) + (sum_bit_col390)) + (sum_bit_col407))
                    - ((2)
                        * ((((sum_bit_col385) * (sum_bit_col390))
                            + ((sum_bit_col390) * (sum_bit_col407)))
                            + ((sum_bit_col407) * (sum_bit_col385)))))
                    + ((((4) * (sum_bit_col385)) * (sum_bit_col390))
                        * (sum_bit_col407)))
                    * (2048)))
                + ((((((sum_bit_col386) + (sum_bit_col391)) + (sum_bit_col408))
                    - ((2)
                        * ((((sum_bit_col386) * (sum_bit_col391))
                            + ((sum_bit_col391) * (sum_bit_col408)))
                            + ((sum_bit_col408) * (sum_bit_col386)))))
                    + ((((4) * (sum_bit_col386)) * (sum_bit_col391))
                        * (sum_bit_col408)))
                    * (4096)))
                + ((((((sum_bit_col387) + (sum_bit_col392)) + (sum_bit_col409))
                    - ((2)
                        * ((((sum_bit_col387) * (sum_bit_col392))
                            + ((sum_bit_col392) * (sum_bit_col409)))
                            + ((sum_bit_col409) * (sum_bit_col387)))))
                    + ((((4) * (sum_bit_col387)) * (sum_bit_col392))
                        * (sum_bit_col409)))
                    * (8192)))
                + ((((((sum_bit_col388) + (sum_bit_col393)) + (sum_bit_col410))
                    - ((2)
                        * ((((sum_bit_col388) * (sum_bit_col393))
                            + ((sum_bit_col393) * (sum_bit_col410)))
                            + ((sum_bit_col410) * (sum_bit_col388)))))
                    + ((((4) * (sum_bit_col388)) * (sum_bit_col393))
                        * (sum_bit_col410)))
                    * (16384)))
                + ((((((sum_bit_col389) + (sum_bit_col394)) + (sum_bit_col411))
                    - ((2)
                        * ((((sum_bit_col389) * (sum_bit_col394))
                            + ((sum_bit_col394) * (sum_bit_col411)))
                            + ((sum_bit_col411) * (sum_bit_col389)))))
                    + ((((4) * (sum_bit_col389)) * (sum_bit_col394)) * (sum_bit_col411)))
                    * (32768))))
            + (((((((((((((((((sum_bit_col251)
                + ((sum_bit_col403) * ((sum_bit_col327) - (sum_bit_col251))))
                + (((sum_bit_col252)
                    + ((sum_bit_col404)
                        * ((sum_bit_col328) - (sum_bit_col252))))
                    * (2)))
                + (((sum_bit_col253)
                    + ((sum_bit_col405)
                        * ((sum_bit_col329) - (sum_bit_col253))))
                    * (4)))
                + (((sum_bit_col254)
                    + ((sum_bit_col406)
                        * ((sum_bit_col330) - (sum_bit_col254))))
                    * (8)))
                + (((sum_bit_col255)
                    + ((sum_bit_col407)
                        * ((sum_bit_col331) - (sum_bit_col255))))
                    * (16)))
                + (((sum_bit_col256)
                    + ((sum_bit_col408)
                        * ((sum_bit_col332) - (sum_bit_col256))))
                    * (32)))
                + (((sum_bit_col257)
                    + ((sum_bit_col409) * ((sum_bit_col333) - (sum_bit_col257))))
                    * (64)))
                + (((sum_bit_col258)
                    + ((sum_bit_col410) * ((sum_bit_col334) - (sum_bit_col258))))
                    * (128)))
                + (((sum_bit_col259)
                    + ((sum_bit_col411) * ((sum_bit_col335) - (sum_bit_col259))))
                    * (256)))
                + (((sum_bit_col260)
                    + ((sum_bit_col412) * ((sum_bit_col336) - (sum_bit_col260))))
                    * (512)))
                + (((sum_bit_col261)
                    + ((sum_bit_col413) * ((sum_bit_col337) - (sum_bit_col261))))
                    * (1024)))
                + (((sum_bit_col262)
                    + ((sum_bit_col414) * ((sum_bit_col338) - (sum_bit_col262))))
                    * (2048)))
                + (((sum_bit_col263)
                    + ((sum_bit_col415) * ((sum_bit_col339) - (sum_bit_col263))))
                    * (4096)))
                + (((sum_bit_col264)
                    + ((sum_bit_col416) * ((sum_bit_col340) - (sum_bit_col264))))
                    * (8192)))
                + (((sum_bit_col265)
                    + ((sum_bit_col417) * ((sum_bit_col341) - (sum_bit_col265))))
                    * (16384)))
                + (((sum_bit_col266)
                    + ((sum_bit_col418) * ((sum_bit_col342) - (sum_bit_col266))))
                    * (32768))))
            + (sha256_rounds_k_hi_3))
            + (input_w_3_limb_1_col23))
            + ((((((((((((((((((((sum_bit_col443) + (sum_bit_col454))
                + (sum_bit_col428))
                - ((2)
                    * ((((sum_bit_col443) * (sum_bit_col454))
                        + ((sum_bit_col454) * (sum_bit_col428)))
                        + ((sum_bit_col428) * (sum_bit_col443)))))
                + ((((4) * (sum_bit_col443)) * (sum_bit_col454))
                    * (sum_bit_col428)))
                + ((((((sum_bit_col444) + (sum_bit_col455))
                    + (sum_bit_col429))
                    - ((2)
                        * ((((sum_bit_col444) * (sum_bit_col455))
                            + ((sum_bit_col455) * (sum_bit_col429)))
                            + ((sum_bit_col429) * (sum_bit_col444)))))
                    + ((((4) * (sum_bit_col444)) * (sum_bit_col455))
                        * (sum_bit_col429)))
                    * (2)))
                + ((((((sum_bit_col445) + (sum_bit_col456))
                    + (sum_bit_col430))
                    - ((2)
                        * ((((sum_bit_col445) * (sum_bit_col456))
                            + ((sum_bit_col456) * (sum_bit_col430)))
                            + ((sum_bit_col430) * (sum_bit_col445)))))
                    + ((((4) * (sum_bit_col445)) * (sum_bit_col456))
                        * (sum_bit_col430)))
                    * (4)))
                + ((((((sum_bit_col446) + (sum_bit_col422)) + (sum_bit_col431))
                    - ((2)
                        * ((((sum_bit_col446) * (sum_bit_col422))
                            + ((sum_bit_col422) * (sum_bit_col431)))
                            + ((sum_bit_col431) * (sum_bit_col446)))))
                    + ((((4) * (sum_bit_col446)) * (sum_bit_col422))
                        * (sum_bit_col431)))
                    * (8)))
                + ((((((sum_bit_col447) + (sum_bit_col423)) + (sum_bit_col432))
                    - ((2)
                        * ((((sum_bit_col447) * (sum_bit_col423))
                            + ((sum_bit_col423) * (sum_bit_col432)))
                            + ((sum_bit_col432) * (sum_bit_col447)))))
                    + ((((4) * (sum_bit_col447)) * (sum_bit_col423))
                        * (sum_bit_col432)))
                    * (16)))
                + ((((((sum_bit_col448) + (sum_bit_col424)) + (sum_bit_col433))
                    - ((2)
                        * ((((sum_bit_col448) * (sum_bit_col424))
                            + ((sum_bit_col424) * (sum_bit_col433)))
                            + ((sum_bit_col433) * (sum_bit_col448)))))
                    + ((((4) * (sum_bit_col448)) * (sum_bit_col424))
                        * (sum_bit_col433)))
                    * (32)))
                + ((((((sum_bit_col449) + (sum_bit_col425)) + (sum_bit_col434))
                    - ((2)
                        * ((((sum_bit_col449) * (sum_bit_col425))
                            + ((sum_bit_col425) * (sum_bit_col434)))
                            + ((sum_bit_col434) * (sum_bit_col449)))))
                    + ((((4) * (sum_bit_col449)) * (sum_bit_col425))
                        * (sum_bit_col434)))
                    * (64)))
                + ((((((sum_bit_col450) + (sum_bit_col426)) + (sum_bit_col435))
                    - ((2)
                        * ((((sum_bit_col450) * (sum_bit_col426))
                            + ((sum_bit_col426) * (sum_bit_col435)))
                            + ((sum_bit_col435) * (sum_bit_col450)))))
                    + ((((4) * (sum_bit_col450)) * (sum_bit_col426))
                        * (sum_bit_col435)))
                    * (128)))
                + ((((((sum_bit_col451) + (sum_bit_col427)) + (sum_bit_col436))
                    - ((2)
                        * ((((sum_bit_col451) * (sum_bit_col427))
                            + ((sum_bit_col427) * (sum_bit_col436)))
                            + ((sum_bit_col436) * (sum_bit_col451)))))
                    + ((((4) * (sum_bit_col451)) * (sum_bit_col427))
                        * (sum_bit_col436)))
                    * (256)))
                + ((((((sum_bit_col452) + (sum_bit_col428)) + (sum_bit_col437))
                    - ((2)
                        * ((((sum_bit_col452) * (sum_bit_col428))
                            + ((sum_bit_col428) * (sum_bit_col437)))
                            + ((sum_bit_col437) * (sum_bit_col452)))))
                    + ((((4) * (sum_bit_col452)) * (sum_bit_col428))
                        * (sum_bit_col437)))
                    * (512)))
                + ((((((sum_bit_col453) + (sum_bit_col429)) + (sum_bit_col441))
                    - ((2)
                        * ((((sum_bit_col453) * (sum_bit_col429))
                            + ((sum_bit_col429) * (sum_bit_col441)))
                            + ((sum_bit_col441) * (sum_bit_col453)))))
                    + ((((4) * (sum_bit_col453)) * (sum_bit_col429))
                        * (sum_bit_col441)))
                    * (1024)))
                + ((((((sum_bit_col454) + (sum_bit_col430)) + (sum_bit_col442))
                    - ((2)
                        * ((((sum_bit_col454) * (sum_bit_col430))
                            + ((sum_bit_col430) * (sum_bit_col442)))
                            + ((sum_bit_col442) * (sum_bit_col454)))))
                    + ((((4) * (sum_bit_col454)) * (sum_bit_col430)) * (sum_bit_col442)))
                    * (2048)))
                + ((((((sum_bit_col455) + (sum_bit_col431)) + (sum_bit_col443))
                    - ((2)
                        * ((((sum_bit_col455) * (sum_bit_col431))
                            + ((sum_bit_col431) * (sum_bit_col443)))
                            + ((sum_bit_col443) * (sum_bit_col455)))))
                    + ((((4) * (sum_bit_col455)) * (sum_bit_col431)) * (sum_bit_col443)))
                    * (4096)))
                + ((((((sum_bit_col456) + (sum_bit_col432)) + (sum_bit_col444))
                    - ((2)
                        * ((((sum_bit_col456) * (sum_bit_col432))
                            + ((sum_bit_col432) * (sum_bit_col444)))
                            + ((sum_bit_col444) * (sum_bit_col456)))))
                    + ((((4) * (sum_bit_col456)) * (sum_bit_col432)) * (sum_bit_col444)))
                    * (8192)))
                + ((((((sum_bit_col422) + (sum_bit_col433)) + (sum_bit_col445))
                    - ((2)
                        * ((((sum_bit_col422) * (sum_bit_col433))
                            + ((sum_bit_col433) * (sum_bit_col445)))
                            + ((sum_bit_col445) * (sum_bit_col422)))))
                    + ((((4) * (sum_bit_col422)) * (sum_bit_col433)) * (sum_bit_col445)))
                    * (16384)))
                + ((((((sum_bit_col423) + (sum_bit_col434)) + (sum_bit_col446))
                    - ((2)
                        * ((((sum_bit_col423) * (sum_bit_col434))
                            + ((sum_bit_col434) * (sum_bit_col446)))
                            + ((sum_bit_col446) * (sum_bit_col423)))))
                    + ((((4) * (sum_bit_col423)) * (sum_bit_col434)) * (sum_bit_col446)))
                    * (32768))))
            + ((((((((((((((((((((sum_bit_col441) * (sum_bit_col365))
                + ((sum_bit_col365) * (sum_bit_col289)))
                + ((sum_bit_col289) * (sum_bit_col441)))
                - ((((2) * (sum_bit_col441)) * (sum_bit_col365))
                    * (sum_bit_col289)))
                + ((((((sum_bit_col442) * (sum_bit_col366))
                    + ((sum_bit_col366) * (sum_bit_col290)))
                    + ((sum_bit_col290) * (sum_bit_col442)))
                    - ((((2) * (sum_bit_col442)) * (sum_bit_col366))
                        * (sum_bit_col290)))
                    * (2)))
                + ((((((sum_bit_col443) * (sum_bit_col367))
                    + ((sum_bit_col367) * (sum_bit_col291)))
                    + ((sum_bit_col291) * (sum_bit_col443)))
                    - ((((2) * (sum_bit_col443)) * (sum_bit_col367))
                        * (sum_bit_col291)))
                    * (4)))
                + ((((((sum_bit_col444) * (sum_bit_col368))
                    + ((sum_bit_col368) * (sum_bit_col292)))
                    + ((sum_bit_col292) * (sum_bit_col444)))
                    - ((((2) * (sum_bit_col444)) * (sum_bit_col368))
                        * (sum_bit_col292)))
                    * (8)))
                + ((((((sum_bit_col445) * (sum_bit_col369))
                    + ((sum_bit_col369) * (sum_bit_col293)))
                    + ((sum_bit_col293) * (sum_bit_col445)))
                    - ((((2) * (sum_bit_col445)) * (sum_bit_col369))
                        * (sum_bit_col293)))
                    * (16)))
                + ((((((sum_bit_col446) * (sum_bit_col370))
                    + ((sum_bit_col370) * (sum_bit_col294)))
                    + ((sum_bit_col294) * (sum_bit_col446)))
                    - ((((2) * (sum_bit_col446)) * (sum_bit_col370))
                        * (sum_bit_col294)))
                    * (32)))
                + ((((((sum_bit_col447) * (sum_bit_col371))
                    + ((sum_bit_col371) * (sum_bit_col295)))
                    + ((sum_bit_col295) * (sum_bit_col447)))
                    - ((((2) * (sum_bit_col447)) * (sum_bit_col371))
                        * (sum_bit_col295)))
                    * (64)))
                + ((((((sum_bit_col448) * (sum_bit_col372))
                    + ((sum_bit_col372) * (sum_bit_col296)))
                    + ((sum_bit_col296) * (sum_bit_col448)))
                    - ((((2) * (sum_bit_col448)) * (sum_bit_col372))
                        * (sum_bit_col296)))
                    * (128)))
                + ((((((sum_bit_col449) * (sum_bit_col373))
                    + ((sum_bit_col373) * (sum_bit_col297)))
                    + ((sum_bit_col297) * (sum_bit_col449)))
                    - ((((2) * (sum_bit_col449)) * (sum_bit_col373))
                        * (sum_bit_col297)))
                    * (256)))
                + ((((((sum_bit_col450) * (sum_bit_col374))
                    + ((sum_bit_col374) * (sum_bit_col298)))
                    + ((sum_bit_col298) * (sum_bit_col450)))
                    - ((((2) * (sum_bit_col450)) * (sum_bit_col374))
                        * (sum_bit_col298)))
                    * (512)))
                + ((((((sum_bit_col451) * (sum_bit_col375))
                    + ((sum_bit_col375) * (sum_bit_col299)))
                    + ((sum_bit_col299) * (sum_bit_col451)))
                    - ((((2) * (sum_bit_col451)) * (sum_bit_col375)) * (sum_bit_col299)))
                    * (1024)))
                + ((((((sum_bit_col452) * (sum_bit_col376))
                    + ((sum_bit_col376) * (sum_bit_col300)))
                    + ((sum_bit_col300) * (sum_bit_col452)))
                    - ((((2) * (sum_bit_col452)) * (sum_bit_col376)) * (sum_bit_col300)))
                    * (2048)))
                + ((((((sum_bit_col453) * (sum_bit_col377))
                    + ((sum_bit_col377) * (sum_bit_col301)))
                    + ((sum_bit_col301) * (sum_bit_col453)))
                    - ((((2) * (sum_bit_col453)) * (sum_bit_col377)) * (sum_bit_col301)))
                    * (4096)))
                + ((((((sum_bit_col454) * (sum_bit_col378))
                    + ((sum_bit_col378) * (sum_bit_col302)))
                    + ((sum_bit_col302) * (sum_bit_col454)))
                    - ((((2) * (sum_bit_col454)) * (sum_bit_col378)) * (sum_bit_col302)))
                    * (8192)))
                + ((((((sum_bit_col455) * (sum_bit_col379))
                    + ((sum_bit_col379) * (sum_bit_col303)))
                    + ((sum_bit_col303) * (sum_bit_col455)))
                    - ((((2) * (sum_bit_col455)) * (sum_bit_col379)) * (sum_bit_col303)))
                    * (16384)))
                + ((((((sum_bit_col456) * (sum_bit_col380))
                    + ((sum_bit_col380) * (sum_bit_col304)))
                    + ((sum_bit_col304) * (sum_bit_col456)))
                    - ((((2) * (sum_bit_col456)) * (sum_bit_col380)) * (sum_bit_col304)))
                    * (32768))))
            + (((carry_lo_bit_col514) + ((carry_lo_bit_col515) * (2)))
                + ((carry_lo_bit_col516) * (4))))
            - ((((((((((((((((sum_bit_col517) + ((sum_bit_col518) * (2)))
                + ((sum_bit_col519) * (4)))
                + ((sum_bit_col520) * (8)))
                + ((sum_bit_col521) * (16)))
                + ((sum_bit_col522) * (32)))
                + ((sum_bit_col523) * (64)))
                + ((sum_bit_col524) * (128)))
                + ((sum_bit_col525) * (256)))
                + ((sum_bit_col526) * (512)))
                + ((sum_bit_col527) * (1024)))
                + ((sum_bit_col528) * (2048)))
                + ((sum_bit_col529) * (4096)))
                + ((sum_bit_col530) * (8192)))
                + ((sum_bit_col531) * (16384)))
                + ((sum_bit_col532) * (32768))))
            - ((65536)
                * (((carry_hi_bit_col533) + ((carry_hi_bit_col534) * (2)))
                    + ((carry_hi_bit_col535) * (4))))
    );
    acc.add_constraint(context, constraint_523_value);

    // state_out low limb.
    let constraint_524_value = eval!(
        context,
        (input_state_out_0_limb_0_col24)
            - ((((((((((((((((sum_bit_col498) + ((sum_bit_col499) * (2)))
                + ((sum_bit_col500) * (4)))
                + ((sum_bit_col501) * (8)))
                + ((sum_bit_col502) * (16)))
                + ((sum_bit_col503) * (32)))
                + ((sum_bit_col504) * (64)))
                + ((sum_bit_col505) * (128)))
                + ((sum_bit_col506) * (256)))
                + ((sum_bit_col507) * (512)))
                + ((sum_bit_col508) * (1024)))
                + ((sum_bit_col509) * (2048)))
                + ((sum_bit_col510) * (4096)))
                + ((sum_bit_col511) * (8192)))
                + ((sum_bit_col512) * (16384)))
                + ((sum_bit_col513) * (32768)))
    );
    acc.add_constraint(context, constraint_524_value);

    // state_out high limb.
    let constraint_525_value = eval!(
        context,
        (input_state_out_0_limb_1_col25)
            - ((((((((((((((((sum_bit_col517) + ((sum_bit_col518) * (2)))
                + ((sum_bit_col519) * (4)))
                + ((sum_bit_col520) * (8)))
                + ((sum_bit_col521) * (16)))
                + ((sum_bit_col522) * (32)))
                + ((sum_bit_col523) * (64)))
                + ((sum_bit_col524) * (128)))
                + ((sum_bit_col525) * (256)))
                + ((sum_bit_col526) * (512)))
                + ((sum_bit_col527) * (1024)))
                + ((sum_bit_col528) * (2048)))
                + ((sum_bit_col529) * (4096)))
                + ((sum_bit_col530) * (8192)))
                + ((sum_bit_col531) * (16384)))
                + ((sum_bit_col532) * (32768)))
    );
    acc.add_constraint(context, constraint_525_value);

    // state_out low limb.
    let constraint_526_value = eval!(
        context,
        (input_state_out_1_limb_0_col26)
            - ((((((((((((((((sum_bit_col422) + ((sum_bit_col423) * (2)))
                + ((sum_bit_col424) * (4)))
                + ((sum_bit_col425) * (8)))
                + ((sum_bit_col426) * (16)))
                + ((sum_bit_col427) * (32)))
                + ((sum_bit_col428) * (64)))
                + ((sum_bit_col429) * (128)))
                + ((sum_bit_col430) * (256)))
                + ((sum_bit_col431) * (512)))
                + ((sum_bit_col432) * (1024)))
                + ((sum_bit_col433) * (2048)))
                + ((sum_bit_col434) * (4096)))
                + ((sum_bit_col435) * (8192)))
                + ((sum_bit_col436) * (16384)))
                + ((sum_bit_col437) * (32768)))
    );
    acc.add_constraint(context, constraint_526_value);

    // state_out high limb.
    let constraint_527_value = eval!(
        context,
        (input_state_out_1_limb_1_col27)
            - ((((((((((((((((sum_bit_col441) + ((sum_bit_col442) * (2)))
                + ((sum_bit_col443) * (4)))
                + ((sum_bit_col444) * (8)))
                + ((sum_bit_col445) * (16)))
                + ((sum_bit_col446) * (32)))
                + ((sum_bit_col447) * (64)))
                + ((sum_bit_col448) * (128)))
                + ((sum_bit_col449) * (256)))
                + ((sum_bit_col450) * (512)))
                + ((sum_bit_col451) * (1024)))
                + ((sum_bit_col452) * (2048)))
                + ((sum_bit_col453) * (4096)))
                + ((sum_bit_col454) * (8192)))
                + ((sum_bit_col455) * (16384)))
                + ((sum_bit_col456) * (32768)))
    );
    acc.add_constraint(context, constraint_527_value);

    // state_out low limb.
    let constraint_528_value = eval!(
        context,
        (input_state_out_2_limb_0_col28)
            - ((((((((((((((((sum_bit_col346) + ((sum_bit_col347) * (2)))
                + ((sum_bit_col348) * (4)))
                + ((sum_bit_col349) * (8)))
                + ((sum_bit_col350) * (16)))
                + ((sum_bit_col351) * (32)))
                + ((sum_bit_col352) * (64)))
                + ((sum_bit_col353) * (128)))
                + ((sum_bit_col354) * (256)))
                + ((sum_bit_col355) * (512)))
                + ((sum_bit_col356) * (1024)))
                + ((sum_bit_col357) * (2048)))
                + ((sum_bit_col358) * (4096)))
                + ((sum_bit_col359) * (8192)))
                + ((sum_bit_col360) * (16384)))
                + ((sum_bit_col361) * (32768)))
    );
    acc.add_constraint(context, constraint_528_value);

    // state_out high limb.
    let constraint_529_value = eval!(
        context,
        (input_state_out_2_limb_1_col29)
            - ((((((((((((((((sum_bit_col365) + ((sum_bit_col366) * (2)))
                + ((sum_bit_col367) * (4)))
                + ((sum_bit_col368) * (8)))
                + ((sum_bit_col369) * (16)))
                + ((sum_bit_col370) * (32)))
                + ((sum_bit_col371) * (64)))
                + ((sum_bit_col372) * (128)))
                + ((sum_bit_col373) * (256)))
                + ((sum_bit_col374) * (512)))
                + ((sum_bit_col375) * (1024)))
                + ((sum_bit_col376) * (2048)))
                + ((sum_bit_col377) * (4096)))
                + ((sum_bit_col378) * (8192)))
                + ((sum_bit_col379) * (16384)))
                + ((sum_bit_col380) * (32768)))
    );
    acc.add_constraint(context, constraint_529_value);

    // state_out low limb.
    let constraint_530_value = eval!(
        context,
        (input_state_out_3_limb_0_col30)
            - ((((((((((((((((sum_bit_col270) + ((sum_bit_col271) * (2)))
                + ((sum_bit_col272) * (4)))
                + ((sum_bit_col273) * (8)))
                + ((sum_bit_col274) * (16)))
                + ((sum_bit_col275) * (32)))
                + ((sum_bit_col276) * (64)))
                + ((sum_bit_col277) * (128)))
                + ((sum_bit_col278) * (256)))
                + ((sum_bit_col279) * (512)))
                + ((sum_bit_col280) * (1024)))
                + ((sum_bit_col281) * (2048)))
                + ((sum_bit_col282) * (4096)))
                + ((sum_bit_col283) * (8192)))
                + ((sum_bit_col284) * (16384)))
                + ((sum_bit_col285) * (32768)))
    );
    acc.add_constraint(context, constraint_530_value);

    // state_out high limb.
    let constraint_531_value = eval!(
        context,
        (input_state_out_3_limb_1_col31)
            - ((((((((((((((((sum_bit_col289) + ((sum_bit_col290) * (2)))
                + ((sum_bit_col291) * (4)))
                + ((sum_bit_col292) * (8)))
                + ((sum_bit_col293) * (16)))
                + ((sum_bit_col294) * (32)))
                + ((sum_bit_col295) * (64)))
                + ((sum_bit_col296) * (128)))
                + ((sum_bit_col297) * (256)))
                + ((sum_bit_col298) * (512)))
                + ((sum_bit_col299) * (1024)))
                + ((sum_bit_col300) * (2048)))
                + ((sum_bit_col301) * (4096)))
                + ((sum_bit_col302) * (8192)))
                + ((sum_bit_col303) * (16384)))
                + ((sum_bit_col304) * (32768)))
    );
    acc.add_constraint(context, constraint_531_value);

    // state_out low limb.
    let constraint_532_value = eval!(
        context,
        (input_state_out_4_limb_0_col32)
            - ((((((((((((((((sum_bit_col460) + ((sum_bit_col461) * (2)))
                + ((sum_bit_col462) * (4)))
                + ((sum_bit_col463) * (8)))
                + ((sum_bit_col464) * (16)))
                + ((sum_bit_col465) * (32)))
                + ((sum_bit_col466) * (64)))
                + ((sum_bit_col467) * (128)))
                + ((sum_bit_col468) * (256)))
                + ((sum_bit_col469) * (512)))
                + ((sum_bit_col470) * (1024)))
                + ((sum_bit_col471) * (2048)))
                + ((sum_bit_col472) * (4096)))
                + ((sum_bit_col473) * (8192)))
                + ((sum_bit_col474) * (16384)))
                + ((sum_bit_col475) * (32768)))
    );
    acc.add_constraint(context, constraint_532_value);

    // state_out high limb.
    let constraint_533_value = eval!(
        context,
        (input_state_out_4_limb_1_col33)
            - ((((((((((((((((sum_bit_col479) + ((sum_bit_col480) * (2)))
                + ((sum_bit_col481) * (4)))
                + ((sum_bit_col482) * (8)))
                + ((sum_bit_col483) * (16)))
                + ((sum_bit_col484) * (32)))
                + ((sum_bit_col485) * (64)))
                + ((sum_bit_col486) * (128)))
                + ((sum_bit_col487) * (256)))
                + ((sum_bit_col488) * (512)))
                + ((sum_bit_col489) * (1024)))
                + ((sum_bit_col490) * (2048)))
                + ((sum_bit_col491) * (4096)))
                + ((sum_bit_col492) * (8192)))
                + ((sum_bit_col493) * (16384)))
                + ((sum_bit_col494) * (32768)))
    );
    acc.add_constraint(context, constraint_533_value);

    // state_out low limb.
    let constraint_534_value = eval!(
        context,
        (input_state_out_5_limb_0_col34)
            - ((((((((((((((((sum_bit_col384) + ((sum_bit_col385) * (2)))
                + ((sum_bit_col386) * (4)))
                + ((sum_bit_col387) * (8)))
                + ((sum_bit_col388) * (16)))
                + ((sum_bit_col389) * (32)))
                + ((sum_bit_col390) * (64)))
                + ((sum_bit_col391) * (128)))
                + ((sum_bit_col392) * (256)))
                + ((sum_bit_col393) * (512)))
                + ((sum_bit_col394) * (1024)))
                + ((sum_bit_col395) * (2048)))
                + ((sum_bit_col396) * (4096)))
                + ((sum_bit_col397) * (8192)))
                + ((sum_bit_col398) * (16384)))
                + ((sum_bit_col399) * (32768)))
    );
    acc.add_constraint(context, constraint_534_value);

    // state_out high limb.
    let constraint_535_value = eval!(
        context,
        (input_state_out_5_limb_1_col35)
            - ((((((((((((((((sum_bit_col403) + ((sum_bit_col404) * (2)))
                + ((sum_bit_col405) * (4)))
                + ((sum_bit_col406) * (8)))
                + ((sum_bit_col407) * (16)))
                + ((sum_bit_col408) * (32)))
                + ((sum_bit_col409) * (64)))
                + ((sum_bit_col410) * (128)))
                + ((sum_bit_col411) * (256)))
                + ((sum_bit_col412) * (512)))
                + ((sum_bit_col413) * (1024)))
                + ((sum_bit_col414) * (2048)))
                + ((sum_bit_col415) * (4096)))
                + ((sum_bit_col416) * (8192)))
                + ((sum_bit_col417) * (16384)))
                + ((sum_bit_col418) * (32768)))
    );
    acc.add_constraint(context, constraint_535_value);

    // state_out low limb.
    let constraint_536_value = eval!(
        context,
        (input_state_out_6_limb_0_col36)
            - ((((((((((((((((sum_bit_col308) + ((sum_bit_col309) * (2)))
                + ((sum_bit_col310) * (4)))
                + ((sum_bit_col311) * (8)))
                + ((sum_bit_col312) * (16)))
                + ((sum_bit_col313) * (32)))
                + ((sum_bit_col314) * (64)))
                + ((sum_bit_col315) * (128)))
                + ((sum_bit_col316) * (256)))
                + ((sum_bit_col317) * (512)))
                + ((sum_bit_col318) * (1024)))
                + ((sum_bit_col319) * (2048)))
                + ((sum_bit_col320) * (4096)))
                + ((sum_bit_col321) * (8192)))
                + ((sum_bit_col322) * (16384)))
                + ((sum_bit_col323) * (32768)))
    );
    acc.add_constraint(context, constraint_536_value);

    // state_out high limb.
    let constraint_537_value = eval!(
        context,
        (input_state_out_6_limb_1_col37)
            - ((((((((((((((((sum_bit_col327) + ((sum_bit_col328) * (2)))
                + ((sum_bit_col329) * (4)))
                + ((sum_bit_col330) * (8)))
                + ((sum_bit_col331) * (16)))
                + ((sum_bit_col332) * (32)))
                + ((sum_bit_col333) * (64)))
                + ((sum_bit_col334) * (128)))
                + ((sum_bit_col335) * (256)))
                + ((sum_bit_col336) * (512)))
                + ((sum_bit_col337) * (1024)))
                + ((sum_bit_col338) * (2048)))
                + ((sum_bit_col339) * (4096)))
                + ((sum_bit_col340) * (8192)))
                + ((sum_bit_col341) * (16384)))
                + ((sum_bit_col342) * (32768)))
    );
    acc.add_constraint(context, constraint_537_value);

    // state_out low limb.
    let constraint_538_value = eval!(
        context,
        (input_state_out_7_limb_0_col38)
            - ((((((((((((((((sum_bit_col232) + ((sum_bit_col233) * (2)))
                + ((sum_bit_col234) * (4)))
                + ((sum_bit_col235) * (8)))
                + ((sum_bit_col236) * (16)))
                + ((sum_bit_col237) * (32)))
                + ((sum_bit_col238) * (64)))
                + ((sum_bit_col239) * (128)))
                + ((sum_bit_col240) * (256)))
                + ((sum_bit_col241) * (512)))
                + ((sum_bit_col242) * (1024)))
                + ((sum_bit_col243) * (2048)))
                + ((sum_bit_col244) * (4096)))
                + ((sum_bit_col245) * (8192)))
                + ((sum_bit_col246) * (16384)))
                + ((sum_bit_col247) * (32768)))
    );
    acc.add_constraint(context, constraint_538_value);

    // state_out high limb.
    let constraint_539_value = eval!(
        context,
        (input_state_out_7_limb_1_col39)
            - ((((((((((((((((sum_bit_col251) + ((sum_bit_col252) * (2)))
                + ((sum_bit_col253) * (4)))
                + ((sum_bit_col254) * (8)))
                + ((sum_bit_col255) * (16)))
                + ((sum_bit_col256) * (32)))
                + ((sum_bit_col257) * (64)))
                + ((sum_bit_col258) * (128)))
                + ((sum_bit_col259) * (256)))
                + ((sum_bit_col260) * (512)))
                + ((sum_bit_col261) * (1024)))
                + ((sum_bit_col262) * (2048)))
                + ((sum_bit_col263) * (4096)))
                + ((sum_bit_col264) * (8192)))
                + ((sum_bit_col265) * (16384)))
                + ((sum_bit_col266) * (32768)))
    );
    acc.add_constraint(context, constraint_539_value);

    // Use RangeCheck_16.
    let tuple_540 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_state_in_3_limb_0_col6),
    ];
    let numerator_540 = eval!(context, 1);
    acc.add_to_relation(context, numerator_540, tuple_540);

    // Use RangeCheck_16.
    let tuple_541 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_state_in_3_limb_1_col7),
    ];
    let numerator_541 = eval!(context, 1);
    acc.add_to_relation(context, numerator_541, tuple_541);

    // Use RangeCheck_16.
    let tuple_542 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_state_in_7_limb_0_col14),
    ];
    let numerator_542 = eval!(context, 1);
    acc.add_to_relation(context, numerator_542, tuple_542);

    // Use RangeCheck_16.
    let tuple_543 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_state_in_7_limb_1_col15),
    ];
    let numerator_543 = eval!(context, 1);
    acc.add_to_relation(context, numerator_543, tuple_543);

    // Use RangeCheck_16.
    let tuple_544 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_w_0_limb_0_col16),
    ];
    let numerator_544 = eval!(context, 1);
    acc.add_to_relation(context, numerator_544, tuple_544);

    // Use RangeCheck_16.
    let tuple_545 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_w_0_limb_1_col17),
    ];
    let numerator_545 = eval!(context, 1);
    acc.add_to_relation(context, numerator_545, tuple_545);

    // Use RangeCheck_16.
    let tuple_546 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_w_1_limb_0_col18),
    ];
    let numerator_546 = eval!(context, 1);
    acc.add_to_relation(context, numerator_546, tuple_546);

    // Use RangeCheck_16.
    let tuple_547 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_w_1_limb_1_col19),
    ];
    let numerator_547 = eval!(context, 1);
    acc.add_to_relation(context, numerator_547, tuple_547);

    // Use RangeCheck_16.
    let tuple_548 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_w_2_limb_0_col20),
    ];
    let numerator_548 = eval!(context, 1);
    acc.add_to_relation(context, numerator_548, tuple_548);

    // Use RangeCheck_16.
    let tuple_549 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_w_2_limb_1_col21),
    ];
    let numerator_549 = eval!(context, 1);
    acc.add_to_relation(context, numerator_549, tuple_549);

    // Use RangeCheck_16.
    let tuple_550 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_w_3_limb_0_col22),
    ];
    let numerator_550 = eval!(context, 1);
    acc.add_to_relation(context, numerator_550, tuple_550);

    // Use RangeCheck_16.
    let tuple_551 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_w_3_limb_1_col23),
    ];
    let numerator_551 = eval!(context, 1);
    acc.add_to_relation(context, numerator_551, tuple_551);

    // Use Gate.
    let tuple_552 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_in_addr_0),
        eval!(context, input_state_in_0_limb_0_col0),
        eval!(context, input_state_in_0_limb_1_col1),
    ];
    let numerator_552 = eval!(context, 1);
    acc.add_to_relation(context, numerator_552, tuple_552);

    // Use Gate.
    let tuple_553 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_in_addr_1),
        eval!(context, input_state_in_1_limb_0_col2),
        eval!(context, input_state_in_1_limb_1_col3),
    ];
    let numerator_553 = eval!(context, 1);
    acc.add_to_relation(context, numerator_553, tuple_553);

    // Use Gate.
    let tuple_554 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_in_addr_2),
        eval!(context, input_state_in_2_limb_0_col4),
        eval!(context, input_state_in_2_limb_1_col5),
    ];
    let numerator_554 = eval!(context, 1);
    acc.add_to_relation(context, numerator_554, tuple_554);

    // Use Gate.
    let tuple_555 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_in_addr_3),
        eval!(context, input_state_in_3_limb_0_col6),
        eval!(context, input_state_in_3_limb_1_col7),
    ];
    let numerator_555 = eval!(context, 1);
    acc.add_to_relation(context, numerator_555, tuple_555);

    // Use Gate.
    let tuple_556 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_in_addr_4),
        eval!(context, input_state_in_4_limb_0_col8),
        eval!(context, input_state_in_4_limb_1_col9),
    ];
    let numerator_556 = eval!(context, 1);
    acc.add_to_relation(context, numerator_556, tuple_556);

    // Use Gate.
    let tuple_557 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_in_addr_5),
        eval!(context, input_state_in_5_limb_0_col10),
        eval!(context, input_state_in_5_limb_1_col11),
    ];
    let numerator_557 = eval!(context, 1);
    acc.add_to_relation(context, numerator_557, tuple_557);

    // Use Gate.
    let tuple_558 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_in_addr_6),
        eval!(context, input_state_in_6_limb_0_col12),
        eval!(context, input_state_in_6_limb_1_col13),
    ];
    let numerator_558 = eval!(context, 1);
    acc.add_to_relation(context, numerator_558, tuple_558);

    // Use Gate.
    let tuple_559 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_in_addr_7),
        eval!(context, input_state_in_7_limb_0_col14),
        eval!(context, input_state_in_7_limb_1_col15),
    ];
    let numerator_559 = eval!(context, 1);
    acc.add_to_relation(context, numerator_559, tuple_559);

    // Use Gate.
    let tuple_560 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_w_addr_0),
        eval!(context, input_w_0_limb_0_col16),
        eval!(context, input_w_0_limb_1_col17),
    ];
    let numerator_560 = eval!(context, 1);
    acc.add_to_relation(context, numerator_560, tuple_560);

    // Use Gate.
    let tuple_561 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_w_addr_1),
        eval!(context, input_w_1_limb_0_col18),
        eval!(context, input_w_1_limb_1_col19),
    ];
    let numerator_561 = eval!(context, 1);
    acc.add_to_relation(context, numerator_561, tuple_561);

    // Use Gate.
    let tuple_562 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_w_addr_2),
        eval!(context, input_w_2_limb_0_col20),
        eval!(context, input_w_2_limb_1_col21),
    ];
    let numerator_562 = eval!(context, 1);
    acc.add_to_relation(context, numerator_562, tuple_562);

    // Use Gate.
    let tuple_563 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_w_addr_3),
        eval!(context, input_w_3_limb_0_col22),
        eval!(context, input_w_3_limb_1_col23),
    ];
    let numerator_563 = eval!(context, 1);
    acc.add_to_relation(context, numerator_563, tuple_563);

    // Yield Gate.
    let tuple_564 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_out_addr_0),
        eval!(context, input_state_out_0_limb_0_col24),
        eval!(context, input_state_out_0_limb_1_col25),
    ];
    let numerator_564 = eval!(context, -(sha256_rounds_multiplicity));
    acc.add_to_relation(context, numerator_564, tuple_564);

    // Yield Gate.
    let tuple_565 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_out_addr_1),
        eval!(context, input_state_out_1_limb_0_col26),
        eval!(context, input_state_out_1_limb_1_col27),
    ];
    let numerator_565 = eval!(context, -(sha256_rounds_multiplicity));
    acc.add_to_relation(context, numerator_565, tuple_565);

    // Yield Gate.
    let tuple_566 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_out_addr_2),
        eval!(context, input_state_out_2_limb_0_col28),
        eval!(context, input_state_out_2_limb_1_col29),
    ];
    let numerator_566 = eval!(context, -(sha256_rounds_multiplicity));
    acc.add_to_relation(context, numerator_566, tuple_566);

    // Yield Gate.
    let tuple_567 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_out_addr_3),
        eval!(context, input_state_out_3_limb_0_col30),
        eval!(context, input_state_out_3_limb_1_col31),
    ];
    let numerator_567 = eval!(context, -(sha256_rounds_multiplicity));
    acc.add_to_relation(context, numerator_567, tuple_567);

    // Yield Gate.
    let tuple_568 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_out_addr_4),
        eval!(context, input_state_out_4_limb_0_col32),
        eval!(context, input_state_out_4_limb_1_col33),
    ];
    let numerator_568 = eval!(context, -(sha256_rounds_multiplicity));
    acc.add_to_relation(context, numerator_568, tuple_568);

    // Yield Gate.
    let tuple_569 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_out_addr_5),
        eval!(context, input_state_out_5_limb_0_col34),
        eval!(context, input_state_out_5_limb_1_col35),
    ];
    let numerator_569 = eval!(context, -(sha256_rounds_multiplicity));
    acc.add_to_relation(context, numerator_569, tuple_569);

    // Yield Gate.
    let tuple_570 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_out_addr_6),
        eval!(context, input_state_out_6_limb_0_col36),
        eval!(context, input_state_out_6_limb_1_col37),
    ];
    let numerator_570 = eval!(context, -(sha256_rounds_multiplicity));
    acc.add_to_relation(context, numerator_570, tuple_570);

    // Yield Gate.
    let tuple_571 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, sha256_rounds_state_out_addr_7),
        eval!(context, input_state_out_7_limb_0_col38),
        eval!(context, input_state_out_7_limb_1_col39),
    ];
    let numerator_571 = eval!(context, -(sha256_rounds_multiplicity));
    acc.add_to_relation(context, numerator_571, tuple_571);
}

pub struct Component {}
impl<Value: IValue> CircuitEval<Value> for Component {
    fn name(&self) -> String {
        "sha_256_rounds".to_string()
    }

    fn evaluate(
        &self,
        context: &mut Context<Value>,
        component_data: &dyn ComponentDataTrait<Value>,
        acc: &mut CompositionConstraintAccumulator,
    ) {
        accumulate_constraints(component_data.trace_columns(), context, component_data, acc);
    }

    fn trace_columns(&self) -> usize {
        N_TRACE_COLUMNS
    }

    fn interaction_columns(&self) -> usize {
        N_INTERACTION_COLUMNS
    }

    fn relation_uses_per_row(&self) -> &[RelationUse] {
        &RELATION_USES_PER_ROW
    }

    fn log_size(
        &self,
        preprocessed_column_log_sizes: &OrderedHashMap<PreProcessedColumnId, u32>,
    ) -> Option<u32> {
        Some(
            *preprocessed_column_log_sizes
                .get(&PreProcessedColumnId { id: "sha256_rounds_k_lo_0".to_string() })
                .unwrap(),
        )
    }
}
#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use circuits::context::Context;
    use circuits::ivalue::qm31_from_u32s;
    use circuits_stark_verifier::constraint_eval::*;
    use circuits_stark_verifier::test_utils::TestComponentData;
    use stwo::core::fields::qm31::QM31;

    use super::Component;
    #[allow(unused_imports)]
    use crate::components::prelude::PreProcessedColumnId;
    use crate::sample_evaluations_test_data::*;

    #[test]
    fn test_evaluation_result() {
        let component = Component {};
        let mut context: Context<QM31> = Default::default();
        context.enable_assert_eq_on_eval();
        let trace_columns = [
            qm31_from_u32s(1659099300, 905558730, 651199673, 1375009625),
            qm31_from_u32s(1591990121, 771341002, 584090809, 1375009625),
            qm31_from_u32s(1793317658, 1173994186, 785417401, 1375009625),
            qm31_from_u32s(1726208479, 1039776458, 718308537, 1375009625),
            qm31_from_u32s(1390662584, 368687818, 382764217, 1375009625),
            qm31_from_u32s(1323553405, 234470090, 315655353, 1375009625),
            qm31_from_u32s(1524880942, 637123274, 516981945, 1375009625),
            qm31_from_u32s(1457771763, 502905546, 449873081, 1375009625),
            qm31_from_u32s(48489085, 1979300555, 1188070585, 1375009625),
            qm31_from_u32s(2128863553, 1845082826, 1120961721, 1375009625),
            qm31_from_u32s(1852335767, 645078115, 2059236183, 343880121),
            qm31_from_u32s(1919444946, 779295843, 2126345047, 343880121),
            qm31_from_u32s(1986554125, 913513571, 45970264, 343880122),
            qm31_from_u32s(2053663304, 1047731299, 113079128, 343880122),
            qm31_from_u32s(1583899051, 108207203, 1790800727, 343880121),
            qm31_from_u32s(1651008230, 242424931, 1857909591, 343880121),
            qm31_from_u32s(1718117409, 376642659, 1925018455, 343880121),
            qm31_from_u32s(1785226588, 510860387, 1992127319, 343880121),
            qm31_from_u32s(1315462335, 1718819938, 1522365270, 343880121),
            qm31_from_u32s(1382571514, 1853037666, 1589474134, 343880121),
            qm31_from_u32s(1986820986, 913513739, 45970432, 343880178),
            qm31_from_u32s(1919711807, 779296011, 2126345215, 343880177),
            qm31_from_u32s(2121039344, 1181949195, 180188160, 343880178),
            qm31_from_u32s(2053930165, 1047731467, 113079296, 343880178),
            qm31_from_u32s(1718384270, 376642827, 1925018623, 343880177),
            qm31_from_u32s(1651275091, 242425099, 1857909759, 343880177),
            qm31_from_u32s(1852602628, 645078283, 2059236351, 343880177),
            qm31_from_u32s(1785493449, 510860555, 1992127487, 343880177),
            qm31_from_u32s(1449947554, 1987255562, 1656583166, 343880177),
            qm31_from_u32s(1382838375, 1853037834, 1589474302, 343880177),
            qm31_from_u32s(510356977, 108207322, 717059022, 343880161),
            qm31_from_u32s(577466156, 242425050, 784167886, 343880161),
            qm31_from_u32s(376138619, 1987255513, 582841293, 343880161),
            qm31_from_u32s(443247798, 2121473241, 649950157, 343880161),
            qm31_from_u32s(778793693, 645078234, 985494478, 343880161),
            qm31_from_u32s(845902872, 779295962, 1052603342, 343880161),
            qm31_from_u32s(644575335, 376642778, 851276750, 343880161),
            qm31_from_u32s(711684514, 510860506, 918385614, 343880161),
            qm31_from_u32s(1047230409, 1181949146, 1253929934, 343880161),
            qm31_from_u32s(1114339588, 1316166874, 1321038798, 343880161),
            qm31_from_u32s(1717810224, 376642479, 1925018275, 343880061),
            qm31_from_u32s(1650701045, 242424751, 1857909411, 343880061),
            qm31_from_u32s(1583591866, 108207023, 1790800547, 343880061),
            qm31_from_u32s(1516482687, 2121472942, 1723691682, 343880061),
            qm31_from_u32s(1986246940, 913513391, 45970084, 343880062),
            qm31_from_u32s(1919137761, 779295663, 2126344867, 343880061),
            qm31_from_u32s(1852028582, 645077935, 2059236003, 343880061),
            qm31_from_u32s(1784919403, 510860207, 1992127139, 343880061),
            qm31_from_u32s(1180936792, 1450384302, 1388147362, 343880061),
            qm31_from_u32s(1113827613, 1316166574, 1321038498, 343880061),
            qm31_from_u32s(241305891, 1718819697, 448623205, 343880041),
            qm31_from_u32s(308415070, 1853037425, 515732069, 343880041),
            qm31_from_u32s(375524249, 1987255153, 582840933, 343880041),
            qm31_from_u32s(442633428, 2121472881, 649949797, 343880041),
            qm31_from_u32s(509742607, 108206962, 717058662, 343880041),
            qm31_from_u32s(576851786, 242424690, 784167526, 343880041),
            qm31_from_u32s(643960965, 376642418, 851276390, 343880041),
            qm31_from_u32s(711070144, 510860146, 918385254, 343880041),
            qm31_from_u32s(778179323, 645077874, 985494118, 343880041),
            qm31_from_u32s(845288502, 779295602, 1052602982, 343880041),
            qm31_from_u32s(375831434, 1987255333, 582841113, 343880101),
            qm31_from_u32s(308722255, 1853037605, 515732249, 343880101),
            qm31_from_u32s(510049792, 108207142, 717058842, 343880101),
            qm31_from_u32s(442940613, 2121473061, 649949977, 343880101),
            qm31_from_u32s(644268150, 376642598, 851276570, 343880101),
            qm31_from_u32s(577158971, 242424870, 784167706, 343880101),
            qm31_from_u32s(778486508, 645078054, 985494298, 343880101),
            qm31_from_u32s(711377329, 510860326, 918385434, 343880101),
            qm31_from_u32s(912704866, 913513510, 1119712026, 343880101),
            qm31_from_u32s(845595687, 779295782, 1052603162, 343880101),
            qm31_from_u32s(1046820829, 1181948906, 1253929694, 343880081),
            qm31_from_u32s(1113930008, 1316166634, 1321038558, 343880081),
            qm31_from_u32s(912602471, 913513450, 1119711966, 343880081),
            qm31_from_u32s(979711650, 1047731178, 1186820830, 343880081),
            qm31_from_u32s(778384113, 645077994, 985494238, 343880081),
            qm31_from_u32s(845493292, 779295722, 1052603102, 343880081),
            qm31_from_u32s(644165755, 376642538, 851276510, 343880081),
            qm31_from_u32s(711274934, 510860266, 918385374, 343880081),
            qm31_from_u32s(1583694261, 108207083, 1790800607, 343880081),
            qm31_from_u32s(1650803440, 242424811, 1857909471, 343880081),
            qm31_from_u32s(108388425, 1450385012, 314406248, 343880298),
            qm31_from_u32s(41279246, 1316167284, 247297384, 343880298),
            qm31_from_u32s(2121653714, 1181949555, 180188520, 343880298),
            qm31_from_u32s(2054544535, 1047731827, 113079656, 343880298),
            qm31_from_u32s(1987435356, 913514099, 45970792, 343880298),
            qm31_from_u32s(1920326177, 779296371, 2126345575, 343880297),
            qm31_from_u32s(1853216998, 645078643, 2059236711, 343880297),
            qm31_from_u32s(1786107819, 510860915, 1992127847, 343880297),
            qm31_from_u32s(1718998640, 376643187, 1925018983, 343880297),
            qm31_from_u32s(1651889461, 242425459, 1857910119, 343880297),
            qm31_from_u32s(779367739, 645078582, 985494826, 343880277),
            qm31_from_u32s(846476918, 779296310, 1052603690, 343880277),
            qm31_from_u32s(913586097, 913514038, 1119712554, 343880277),
            qm31_from_u32s(980695276, 1047731766, 1186821418, 343880277),
            qm31_from_u32s(510931023, 108207670, 717059370, 343880277),
            qm31_from_u32s(578040202, 242425398, 784168234, 343880277),
            qm31_from_u32s(645149381, 376643126, 851277098, 343880277),
            qm31_from_u32s(712258560, 510860854, 918385962, 343880277),
            qm31_from_u32s(1316241171, 1718820406, 1522365738, 343880277),
            qm31_from_u32s(1383350350, 1853038134, 1589474602, 343880277),
            qm31_from_u32s(1340598866, 536394231, 1198633759, 502514173),
            qm31_from_u32s(1407708045, 670611959, 1265742623, 502514173),
            qm31_from_u32s(1474817224, 804829687, 1332851487, 502514173),
            qm31_from_u32s(1541926403, 939047415, 1399960351, 502514173),
            qm31_from_u32s(1072162150, 2147006966, 930198302, 502514173),
            qm31_from_u32s(1139271329, 133741047, 997307167, 502514173),
            qm31_from_u32s(1206380508, 267958775, 1064416031, 502514173),
            qm31_from_u32s(1273489687, 402176503, 1131524895, 502514173),
            qm31_from_u32s(1877472298, 1610136055, 1735504671, 502514173),
            qm31_from_u32s(1944581477, 1744353783, 1802613535, 502514173),
            qm31_from_u32s(669619552, 1341700661, 527545181, 502514194),
            qm31_from_u32s(602510373, 1207482933, 460436317, 502514194),
            qm31_from_u32s(535401194, 1073265205, 393327453, 502514194),
            qm31_from_u32s(468292015, 939047477, 326218589, 502514194),
            qm31_from_u32s(401182836, 804829749, 259109725, 502514194),
            qm31_from_u32s(334073657, 670612021, 192000861, 502514194),
            qm31_from_u32s(266964478, 536394293, 124891997, 502514194),
            qm31_from_u32s(199855299, 402176565, 57783133, 502514194),
            qm31_from_u32s(132746120, 267958837, 2138157916, 502514193),
            qm31_from_u32s(65636941, 133741109, 2071049052, 502514193),
            qm31_from_u32s(2146113804, 2147007087, 2003940247, 502514213),
            qm31_from_u32s(65739336, 133741169, 2071049112, 502514213),
            qm31_from_u32s(2011895446, 1878571631, 1869722519, 502514213),
            qm31_from_u32s(2079004625, 2012789359, 1936831383, 502514213),
            qm31_from_u32s(267066873, 536394353, 124892057, 502514214),
            qm31_from_u32s(334176052, 670612081, 192000921, 502514214),
            qm31_from_u32s(132848515, 267958897, 2138157976, 502514213),
            qm31_from_u32s(199957694, 402176625, 57783193, 502514214),
            qm31_from_u32s(1609240372, 1073265263, 1467069335, 502514213),
            qm31_from_u32s(1676349551, 1207482991, 1534178199, 502514213),
            qm31_from_u32s(1475124409, 804829867, 1332851667, 502514233),
            qm31_from_u32s(1408015230, 670612139, 1265742803, 502514233),
            qm31_from_u32s(1609342767, 1073265323, 1467069395, 502514233),
            qm31_from_u32s(1542233588, 939047595, 1399960531, 502514233),
            qm31_from_u32s(1206687693, 267958955, 1064416211, 502514233),
            qm31_from_u32s(1139578514, 133741227, 997307347, 502514233),
            qm31_from_u32s(1340906051, 536394411, 1198633939, 502514233),
            qm31_from_u32s(1273796872, 402176683, 1131525075, 502514233),
            qm31_from_u32s(2011997841, 1878571691, 1869722579, 502514233),
            qm31_from_u32s(1944888662, 1744353963, 1802613715, 502514233),
            qm31_from_u32s(1877062718, 1610135815, 1735504431, 502514093),
            qm31_from_u32s(1944171897, 1744353543, 1802613295, 502514093),
            qm31_from_u32s(2011281076, 1878571271, 1869722159, 502514093),
            qm31_from_u32s(2078390255, 2012788999, 1936831023, 502514093),
            qm31_from_u32s(2145499434, 2147006727, 2003939887, 502514093),
            qm31_from_u32s(65124966, 133740809, 2071048752, 502514093),
            qm31_from_u32s(132234145, 267958537, 2138157616, 502514093),
            qm31_from_u32s(199343324, 402176265, 57782833, 502514094),
            qm31_from_u32s(1340189286, 536393991, 1198633519, 502514093),
            qm31_from_u32s(1407298465, 670611719, 1265742383, 502514093),
            qm31_from_u32s(1206073323, 267958595, 1064415851, 502514113),
            qm31_from_u32s(1138964144, 133740867, 997306987, 502514113),
            qm31_from_u32s(1071854965, 2147006786, 930198122, 502514113),
            qm31_from_u32s(1004745786, 2012789058, 863089258, 502514113),
            qm31_from_u32s(1474510039, 804829507, 1332851307, 502514113),
            qm31_from_u32s(1407400860, 670611779, 1265742443, 502514113),
            qm31_from_u32s(1340291681, 536394051, 1198633579, 502514113),
            qm31_from_u32s(1273182502, 402176323, 1131524715, 502514113),
            qm31_from_u32s(1742946755, 1341700419, 1601286763, 502514113),
            qm31_from_u32s(1675837576, 1207482691, 1534177899, 502514113),
            qm31_from_u32s(535094009, 1073265025, 393327273, 502514134),
            qm31_from_u32s(602203188, 1207482753, 460436137, 502514134),
            qm31_from_u32s(400875651, 804829569, 259109545, 502514134),
            qm31_from_u32s(467984830, 939047297, 326218409, 502514134),
            qm31_from_u32s(266657293, 536394113, 124891817, 502514134),
            qm31_from_u32s(333766472, 670611841, 192000681, 502514134),
            qm31_from_u32s(132438935, 267958657, 2138157736, 502514133),
            qm31_from_u32s(199548114, 402176385, 57782953, 502514134),
            qm31_from_u32s(2145704224, 2147006847, 2003940007, 502514133),
            qm31_from_u32s(65329756, 133740929, 2071048872, 502514133),
            qm31_from_u32s(2011588261, 1878571451, 1869722339, 502514153),
            qm31_from_u32s(1944479082, 1744353723, 1802613475, 502514153),
            qm31_from_u32s(2145806619, 2147006907, 2003940067, 502514153),
            qm31_from_u32s(2078697440, 2012789179, 1936831203, 502514153),
            qm31_from_u32s(132541330, 267958717, 2138157796, 502514153),
            qm31_from_u32s(65432151, 133740989, 2071048932, 502514153),
            qm31_from_u32s(266759688, 536394173, 124891877, 502514154),
            qm31_from_u32s(199650509, 402176445, 57783013, 502514154),
            qm31_from_u32s(1474714829, 804829627, 1332851427, 502514153),
            qm31_from_u32s(1407605650, 670611899, 1265742563, 502514153),
            qm31_from_u32s(266042923, 536393753, 124891457, 502514014),
            qm31_from_u32s(333152102, 670611481, 192000321, 502514014),
            qm31_from_u32s(400261281, 804829209, 259109185, 502514014),
            qm31_from_u32s(467370460, 939046937, 326218049, 502514014),
            qm31_from_u32s(2145089854, 2147006487, 2003939647, 502514013),
            qm31_from_u32s(64715386, 133740569, 2071048512, 502514013),
            qm31_from_u32s(131824565, 267958297, 2138157376, 502514013),
            qm31_from_u32s(198933744, 402176025, 57782593, 502514014),
            qm31_from_u32s(1876653138, 1610135575, 1735504191, 502514013),
            qm31_from_u32s(1943762317, 1744353303, 1802613055, 502514013),
            qm31_from_u32s(1742537175, 1341700179, 1601286523, 502514033),
            qm31_from_u32s(1675427996, 1207482451, 1534177659, 502514033),
            qm31_from_u32s(1608318817, 1073264723, 1467068795, 502514033),
            qm31_from_u32s(1541209638, 939046995, 1399959931, 502514033),
            qm31_from_u32s(1474100459, 804829267, 1332851067, 502514033),
            qm31_from_u32s(1406991280, 670611539, 1265742203, 502514033),
            qm31_from_u32s(1339882101, 536393811, 1198633339, 502514033),
            qm31_from_u32s(1272772922, 402176083, 1131524475, 502514033),
            qm31_from_u32s(131926960, 267958357, 2138157436, 502514033),
            qm31_from_u32s(64817781, 133740629, 2071048572, 502514033),
            qm31_from_u32s(1491955610, 670690004, 1265820668, 502540188),
            qm31_from_u32s(1424846431, 536472276, 1198711804, 502540188),
            qm31_from_u32s(1357737252, 402254548, 1131602940, 502540188),
            qm31_from_u32s(1290628073, 268036820, 1064494076, 502540188),
            qm31_from_u32s(1223518894, 133819092, 997385212, 502540188),
            qm31_from_u32s(1156409715, 2147085011, 930276347, 502540188),
            qm31_from_u32s(1089300536, 2012867283, 863167483, 502540188),
            qm31_from_u32s(1022191357, 1878649555, 796058619, 502540188),
            qm31_from_u32s(955082178, 1744431827, 728949755, 502540188),
            qm31_from_u32s(887972999, 1610214099, 661840891, 502540188),
            qm31_from_u32s(15491601, 2012867234, 1936909257, 502540171),
            qm31_from_u32s(82600780, 2147084962, 2004018121, 502540171),
            qm31_from_u32s(149709959, 133819043, 2071126986, 502540171),
            qm31_from_u32s(216819138, 268036771, 2138235850, 502540171),
            qm31_from_u32s(1894538532, 1475996321, 1668473801, 502540171),
            qm31_from_u32s(1961647711, 1610214049, 1735582665, 502540171),
            qm31_from_u32s(2028756890, 1744431777, 1802691529, 502540171),
            qm31_from_u32s(2095866069, 1878649505, 1869800393, 502540171),
            qm31_from_u32s(552365033, 939125411, 326296523, 502540172),
            qm31_from_u32s(619474212, 1073343139, 393405387, 502540172),
            qm31_from_u32s(149976820, 133819211, 2071127154, 502540227),
            qm31_from_u32s(82867641, 2147085130, 2004018289, 502540227),
            qm31_from_u32s(284195178, 402254667, 57861235, 502540228),
            qm31_from_u32s(217085999, 268036939, 2138236018, 502540227),
            qm31_from_u32s(2029023751, 1744431945, 1802691697, 502540227),
            qm31_from_u32s(1961914572, 1610214217, 1735582833, 502540227),
            qm31_from_u32s(15758462, 2012867402, 1936909425, 502540227),
            qm31_from_u32s(2096132930, 1878649673, 1869800561, 502540227),
            qm31_from_u32s(686850252, 1207561035, 460514419, 502540228),
            qm31_from_u32s(619741073, 1073343307, 393405555, 502540228),
            qm31_from_u32s(820966215, 1475996431, 594732087, 502540208),
            qm31_from_u32s(888075394, 1610214159, 661840951, 502540208),
            qm31_from_u32s(686747857, 1207560975, 460514359, 502540208),
            qm31_from_u32s(753857036, 1341778703, 527623223, 502540208),
            qm31_from_u32s(1089402931, 2012867343, 863167543, 502540208),
            qm31_from_u32s(1156512110, 2147085071, 930276407, 502540208),
            qm31_from_u32s(955184573, 1744431887, 728949815, 502540208),
            qm31_from_u32s(1022293752, 1878649615, 796058679, 502540208),
            qm31_from_u32s(284092783, 402254607, 57861175, 502540208),
            qm31_from_u32s(351201962, 536472335, 124970039, 502540208),
            qm31_from_u32s(2028449705, 1744431597, 1802691349, 502540111),
            qm31_from_u32s(1961340526, 1610213869, 1735582485, 502540111),
            qm31_from_u32s(1894231347, 1475996141, 1668473621, 502540111),
            qm31_from_u32s(1827122168, 1341778413, 1601364757, 502540111),
            qm31_from_u32s(149402774, 133818863, 2071126806, 502540111),
            qm31_from_u32s(82293595, 2147084782, 2004017941, 502540111),
            qm31_from_u32s(15184416, 2012867054, 1936909077, 502540111),
            qm31_from_u32s(2095558884, 1878649325, 1869800213, 502540111),
            qm31_from_u32s(417839490, 670689775, 192078615, 502540112),
            qm31_from_u32s(350730311, 536472047, 124969751, 502540112),
            qm31_from_u32s(551955453, 939125171, 326296283, 502540092),
            qm31_from_u32s(619064632, 1073342899, 393405147, 502540092),
            qm31_from_u32s(686173811, 1207560627, 460514011, 502540092),
            qm31_from_u32s(753282990, 1341778355, 527622875, 502540092),
            qm31_from_u32s(820392169, 1475996083, 594731739, 502540092),
            qm31_from_u32s(887501348, 1610213811, 661840603, 502540092),
            qm31_from_u32s(954610527, 1744431539, 728949467, 502540092),
            qm31_from_u32s(1021719706, 1878649267, 796058331, 502540092),
            qm31_from_u32s(15082021, 2012866994, 1936909017, 502540091),
            qm31_from_u32s(82191200, 2147084722, 2004017881, 502540091),
            qm31_from_u32s(686480996, 1207560807, 460514191, 502540152),
            qm31_from_u32s(619371817, 1073343079, 393405327, 502540152),
            qm31_from_u32s(820699354, 1475996263, 594731919, 502540152),
            qm31_from_u32s(753590175, 1341778535, 527623055, 502540152),
            qm31_from_u32s(954917712, 1744431719, 728949647, 502540152),
            qm31_from_u32s(887808533, 1610213991, 661840783, 502540152),
            qm31_from_u32s(1089136070, 2012867175, 863167375, 502540152),
            qm31_from_u32s(1022026891, 1878649447, 796058511, 502540152),
            qm31_from_u32s(149607564, 133818983, 2071126926, 502540151),
            qm31_from_u32s(82498385, 2147084902, 2004018061, 502540151),
            qm31_from_u32s(1357470391, 402254380, 1131602772, 502540132),
            qm31_from_u32s(1424579570, 536472108, 1198711636, 502540132),
            qm31_from_u32s(1223252033, 133818924, 997385044, 502540132),
            qm31_from_u32s(1290361212, 268036652, 1064493908, 502540132),
            qm31_from_u32s(1089033675, 2012867115, 863167315, 502540132),
            qm31_from_u32s(1156142854, 2147084843, 930276179, 502540132),
            qm31_from_u32s(954815317, 1744431659, 728949587, 502540132),
            qm31_from_u32s(1021924496, 1878649387, 796058451, 502540132),
            qm31_from_u32s(820596959, 1475996203, 594731859, 502540132),
            qm31_from_u32s(887706138, 1610213931, 661840723, 502540132),
            qm31_from_u32s(417429910, 670689535, 192078375, 502540032),
            qm31_from_u32s(350320731, 536471807, 124969511, 502540032),
            qm31_from_u32s(283211552, 402254079, 57860647, 502540032),
            qm31_from_u32s(216102373, 268036351, 2138235430, 502540031),
            qm31_from_u32s(148993194, 133818623, 2071126566, 502540031),
            qm31_from_u32s(81884015, 2147084542, 2004017701, 502540031),
            qm31_from_u32s(14774836, 2012866814, 1936908837, 502540031),
            qm31_from_u32s(2095149304, 1878649085, 1869799973, 502540031),
            qm31_from_u32s(954303342, 1744431359, 728949287, 502540032),
            qm31_from_u32s(887194163, 1610213631, 661840423, 502540032),
            qm31_from_u32s(1088419305, 2012866755, 863166955, 502540012),
            qm31_from_u32s(1155528484, 2147084483, 930275819, 502540012),
            qm31_from_u32s(1222637663, 133818564, 997384684, 502540012),
            qm31_from_u32s(1289746842, 268036292, 1064493548, 502540012),
            qm31_from_u32s(819982589, 1475995843, 594731499, 502540012),
            qm31_from_u32s(887091768, 1610213571, 661840363, 502540012),
            qm31_from_u32s(954200947, 1744431299, 728949227, 502540012),
            qm31_from_u32s(1021310126, 1878649027, 796058091, 502540012),
            qm31_from_u32s(551545873, 939124931, 326296043, 502540012),
            qm31_from_u32s(618655052, 1073342659, 393404907, 502540012),
            qm31_from_u32s(732050662, 1341756416, 527600936, 502532779),
            qm31_from_u32s(799159841, 1475974144, 594709800, 502532779),
            qm31_from_u32s(597832304, 1073320960, 393383208, 502532779),
            qm31_from_u32s(664941483, 1207538688, 460492072, 502532779),
            qm31_from_u32s(463613946, 804885504, 259165480, 502532779),
            qm31_from_u32s(530723125, 939103232, 326274344, 502532779),
            qm31_from_u32s(329395588, 536450048, 124947752, 502532779),
            qm31_from_u32s(396504767, 670667776, 192056616, 502532779),
            qm31_from_u32s(1268924094, 268014593, 1064471849, 502532779),
            qm31_from_u32s(1336033273, 402232321, 1131580713, 502532779),
            qm31_from_u32s(61061267, 2147062843, 2003996002, 502532798),
            qm31_from_u32s(2141435735, 2012845114, 1936887138, 502532798),
            qm31_from_u32s(195279625, 268014652, 2138213731, 502532798),
            qm31_from_u32s(128170446, 133796924, 2071104867, 502532798),
            qm31_from_u32s(329497983, 536450108, 124947812, 502532799),
            qm31_from_u32s(262388804, 402232380, 57838948, 502532799),
            qm31_from_u32s(463716341, 804885564, 259165540, 502532799),
            qm31_from_u32s(396607162, 670667836, 192056676, 502532799),
            qm31_from_u32s(597934699, 1073321020, 393383268, 502532799),
            qm31_from_u32s(530825520, 939103292, 326274404, 502532799),
            qm31_from_u32s(2074019371, 1878627206, 1869778094, 502532738),
            qm31_from_u32s(2141128550, 2012844934, 1936886958, 502532738),
            qm31_from_u32s(60754082, 2147062663, 2003995822, 502532738),
            qm31_from_u32s(127863261, 133796744, 2071104687, 502532738),
            qm31_from_u32s(194972440, 268014472, 2138213551, 502532738),
            qm31_from_u32s(262081619, 402232200, 57838768, 502532739),
            qm31_from_u32s(329190798, 536449928, 124947632, 502532739),
            qm31_from_u32s(396299977, 670667656, 192056496, 502532739),
            qm31_from_u32s(463409156, 804885384, 259165360, 502532739),
            qm31_from_u32s(530518335, 939103112, 326274224, 502532739),
            qm31_from_u32s(1403040057, 536449989, 1198689517, 502532759),
            qm31_from_u32s(1335930878, 402232261, 1131580653, 502532759),
            qm31_from_u32s(1268821699, 268014533, 1064471789, 502532759),
            qm31_from_u32s(1201712520, 133796805, 997362925, 502532759),
            qm31_from_u32s(1671476773, 1073320901, 1467124973, 502532759),
            qm31_from_u32s(1604367594, 939103173, 1400016109, 502532759),
            qm31_from_u32s(1537258415, 804885445, 1332907245, 502532759),
            qm31_from_u32s(1470149236, 670667717, 1265798381, 502532759),
            qm31_from_u32s(866166625, 1610191812, 661818604, 502532759),
            qm31_from_u32s(799057446, 1475974084, 594709740, 502532759),
            qm31_from_u32s(195546486, 268014820, 2138213899, 502532854),
            qm31_from_u32s(262655665, 402232548, 57839116, 502532855),
            qm31_from_u32s(61328128, 2147063011, 2003996170, 502532854),
            qm31_from_u32s(128437307, 133797092, 2071105035, 502532854),
            qm31_from_u32s(463983202, 804885732, 259165708, 502532855),
            qm31_from_u32s(531092381, 939103460, 326274572, 502532855),
            qm31_from_u32s(329764844, 536450276, 124947980, 502532855),
            qm31_from_u32s(396874023, 670668004, 192056844, 502532855),
            qm31_from_u32s(732419918, 1341756644, 527601164, 502532855),
            qm31_from_u32s(799529097, 1475974372, 594710028, 502532855),
            qm31_from_u32s(1672050819, 1073321249, 1467125321, 502532875),
            qm31_from_u32s(1604941640, 939103521, 1400016457, 502532875),
            qm31_from_u32s(1806269177, 1341756705, 1601343049, 502532875),
            qm31_from_u32s(1739159998, 1207538977, 1534234185, 502532875),
            qm31_from_u32s(1403614103, 536450337, 1198689865, 502532875),
            qm31_from_u32s(1336504924, 402232609, 1131581001, 502532875),
            qm31_from_u32s(1537832461, 804885793, 1332907593, 502532875),
            qm31_from_u32s(1470723282, 670668065, 1265798729, 502532875),
            qm31_from_u32s(1135177387, 2147063072, 930254408, 502532875),
            qm31_from_u32s(1068068208, 2012845344, 863145544, 502532875),
            qm31_from_u32s(1537525276, 804885613, 1332907413, 502532815),
            qm31_from_u32s(1604634455, 939103341, 1400016277, 502532815),
            qm31_from_u32s(1671743634, 1073321069, 1467125141, 502532815),
            qm31_from_u32s(1738852813, 1207538797, 1534234005, 502532815),
            qm31_from_u32s(1269088560, 268014701, 1064471957, 502532815),
            qm31_from_u32s(1336197739, 402232429, 1131580821, 502532815),
            qm31_from_u32s(1403306918, 536450157, 1198689685, 502532815),
            qm31_from_u32s(1470416097, 670667885, 1265798549, 502532815),
            qm31_from_u32s(1000651844, 1878627436, 796036500, 502532815),
            qm31_from_u32s(1067761023, 2012845164, 863145364, 502532815),
            qm31_from_u32s(866535881, 1610192040, 661818832, 502532835),
            qm31_from_u32s(799426702, 1475974312, 594709968, 502532835),
            qm31_from_u32s(732317523, 1341756584, 527601104, 502532835),
            qm31_from_u32s(665208344, 1207538856, 460492240, 502532835),
            qm31_from_u32s(598099165, 1073321128, 393383376, 502532835),
            qm31_from_u32s(530989986, 939103400, 326274512, 502532835),
            qm31_from_u32s(463880807, 804885672, 259165648, 502532835),
            qm31_from_u32s(396771628, 670667944, 192056784, 502532835),
            qm31_from_u32s(1403409313, 536450217, 1198689745, 502532835),
            qm31_from_u32s(1336300134, 402232489, 1131580881, 502532835),
            qm31_from_u32s(1806576362, 1341756885, 1601343229, 502532935),
            qm31_from_u32s(1873685541, 1475974613, 1668452093, 502532935),
            qm31_from_u32s(1672358004, 1073321429, 1467125501, 502532935),
            qm31_from_u32s(1739467183, 1207539157, 1534234365, 502532935),
            qm31_from_u32s(1538139646, 804885973, 1332907773, 502532935),
            qm31_from_u32s(1605248825, 939103701, 1400016637, 502532935),
            qm31_from_u32s(1403921288, 536450517, 1198690045, 502532935),
            qm31_from_u32s(1471030467, 670668245, 1265798909, 502532935),
            qm31_from_u32s(1269702930, 268015061, 1064472317, 502532935),
            qm31_from_u32s(1336812109, 402232789, 1131581181, 502532935),
            qm31_from_u32s(1135586967, 2147063312, 930254648, 502532955),
            qm31_from_u32s(1068477788, 2012845584, 863145784, 502532955),
            qm31_from_u32s(1269805325, 268015121, 1064472377, 502532955),
            qm31_from_u32s(1202696146, 133797393, 997363513, 502532955),
            qm31_from_u32s(1404023683, 536450577, 1198690105, 502532955),
            qm31_from_u32s(1336914504, 402232849, 1131581241, 502532955),
            qm31_from_u32s(1538242041, 804886033, 1332907833, 502532955),
            qm31_from_u32s(1471132862, 670668305, 1265798969, 502532955),
            qm31_from_u32s(598713535, 1073321488, 393383736, 502532955),
            qm31_from_u32s(531604356, 939103760, 326274872, 502532955),
            qm31_from_u32s(1176508559, 402090889, 1131439281, 502485635),
            qm31_from_u32s(1109399380, 267873161, 1064330417, 502485635),
            qm31_from_u32s(1310726917, 670526345, 1265657009, 502485635),
            qm31_from_u32s(1243617738, 536308617, 1198548145, 502485635),
            qm31_from_u32s(1444945275, 938961801, 1399874737, 502485635),
            qm31_from_u32s(1377836096, 804744073, 1332765873, 502485635),
            qm31_from_u32s(1579163633, 1207397257, 1534092465, 502485635),
            qm31_from_u32s(1512054454, 1073179529, 1466983601, 502485635),
            qm31_from_u32s(639635127, 1475832712, 594568368, 502485635),
            qm31_from_u32s(572525948, 1341614984, 527459504, 502485635),
            qm31_from_u32s(1847497954, 1744268109, 1802527861, 502485615),
            qm31_from_u32s(1914607133, 1878485837, 1869636725, 502485615),
            qm31_from_u32s(1713279596, 1475832653, 1668310133, 502485615),
            qm31_from_u32s(1780388775, 1610050381, 1735418997, 502485615),
            qm31_from_u32s(1579061238, 1207397197, 1534092405, 502485615),
            qm31_from_u32s(1646170417, 1341614925, 1601201269, 502485615),
            qm31_from_u32s(1444842880, 938961741, 1399874677, 502485615),
            qm31_from_u32s(1511952059, 1073179469, 1466983541, 502485615),
            qm31_from_u32s(1310624522, 670526285, 1265656949, 502485615),
            qm31_from_u32s(1377733701, 804744013, 1332765813, 502485615),
            qm31_from_u32s(370993621, 938961680, 326132792, 502485595),
            qm31_from_u32s(303884442, 804743952, 259023928, 502485595),
            qm31_from_u32s(236775263, 670526224, 191915064, 502485595),
            qm31_from_u32s(169666084, 536308496, 124806200, 502485595),
            qm31_from_u32s(639430337, 1475832592, 594568248, 502485595),
            qm31_from_u32s(572321158, 1341614864, 527459384, 502485595),
            qm31_from_u32s(505211979, 1207397136, 460350520, 502485595),
            qm31_from_u32s(438102800, 1073179408, 393241656, 502485595),
            qm31_from_u32s(907867053, 2012703504, 863003704, 502485595),
            qm31_from_u32s(840757874, 1878485776, 795894840, 502485595),
            qm31_from_u32s(1041983016, 133655253, 997221373, 502485575),
            qm31_from_u32s(1109092195, 267872981, 1064330237, 502485575),
            qm31_from_u32s(1176201374, 402090709, 1131439101, 502485575),
            qm31_from_u32s(1243310553, 536308437, 1198547965, 502485575),
            qm31_from_u32s(1310419732, 670526165, 1265656829, 502485575),
            qm31_from_u32s(1377528911, 804743893, 1332765693, 502485575),
            qm31_from_u32s(1444638090, 938961621, 1399874557, 502485575),
            qm31_from_u32s(1511747269, 1073179349, 1466983421, 502485575),
            qm31_from_u32s(505109584, 1207397076, 460350460, 502485575),
            qm31_from_u32s(572218763, 1341614804, 527459324, 502485575),
            qm31_from_u32s(640044707, 1475832952, 594568608, 502485715),
            qm31_from_u32s(572935528, 1341615224, 527459744, 502485715),
            qm31_from_u32s(774263065, 1744268408, 728786336, 502485715),
            qm31_from_u32s(707153886, 1610050680, 661677472, 502485715),
            qm31_from_u32s(371607991, 938962040, 326133152, 502485715),
            qm31_from_u32s(304498812, 804744312, 259024288, 502485715),
            qm31_from_u32s(505826349, 1207397496, 460350880, 502485715),
            qm31_from_u32s(438717170, 1073179768, 393242016, 502485715),
            qm31_from_u32s(1176918139, 402091129, 1131439521, 502485715),
            qm31_from_u32s(1109808960, 267873401, 1064330657, 502485715),
            qm31_from_u32s(1311034102, 670526525, 1265657189, 502485695),
            qm31_from_u32s(1378143281, 804744253, 1332766053, 502485695),
            qm31_from_u32s(1176815744, 402091069, 1131439461, 502485695),
            qm31_from_u32s(1243924923, 536308797, 1198548325, 502485695),
            qm31_from_u32s(1579470818, 1207397437, 1534092645, 502485695),
            qm31_from_u32s(1646579997, 1341615165, 1601201509, 502485695),
            qm31_from_u32s(1445252460, 938961981, 1399874917, 502485695),
            qm31_from_u32s(1512361639, 1073179709, 1466983781, 502485695),
            qm31_from_u32s(774160670, 1744268348, 728786276, 502485695),
            qm31_from_u32s(841269849, 1878486076, 795895140, 502485695),
            qm31_from_u32s(1982023497, 2012703745, 1936745769, 502485675),
            qm31_from_u32s(1914914318, 1878486017, 1869636905, 502485675),
            qm31_from_u32s(1847805139, 1744268289, 1802528041, 502485675),
            qm31_from_u32s(1780695960, 1610050561, 1735419177, 502485675),
            qm31_from_u32s(1713586781, 1475832833, 1668310313, 502485675),
            qm31_from_u32s(1646477602, 1341615105, 1601201449, 502485675),
            qm31_from_u32s(1579368423, 1207397377, 1534092585, 502485675),
            qm31_from_u32s(1512259244, 1073179649, 1466983721, 502485675),
            qm31_from_u32s(1445150065, 938961921, 1399874857, 502485675),
            qm31_from_u32s(1378040886, 804744193, 1332765993, 502485675),
            qm31_from_u32s(505519164, 1207397316, 460350700, 502485655),
            qm31_from_u32s(572628343, 1341615044, 527459564, 502485655),
            qm31_from_u32s(639737522, 1475832772, 594568428, 502485655),
            qm31_from_u32s(706846701, 1610050500, 661677292, 502485655),
            qm31_from_u32s(237082448, 670526404, 191915244, 502485655),
            qm31_from_u32s(304191627, 804744132, 259024108, 502485655),
            qm31_from_u32s(371300806, 938961860, 326132972, 502485655),
            qm31_from_u32s(438409985, 1073179588, 393241836, 502485655),
            qm31_from_u32s(1042392596, 133655493, 997221613, 502485655),
            qm31_from_u32s(1109501775, 267873221, 1064330477, 502485655),
            qm31_from_u32s(101982859, 402090420, 57696988, 502485479),
            qm31_from_u32s(34873680, 267872692, 2138071771, 502485478),
            qm31_from_u32s(236201217, 670525876, 191914716, 502485479),
            qm31_from_u32s(169092038, 536308148, 124805852, 502485479),
            qm31_from_u32s(370419575, 938961332, 326132444, 502485479),
            qm31_from_u32s(303310396, 804743604, 259023580, 502485479),
            qm31_from_u32s(504637933, 1207396788, 460350172, 502485479),
            qm31_from_u32s(437528754, 1073179060, 393241308, 502485479),
            qm31_from_u32s(638856291, 1475832244, 594567900, 502485479),
            qm31_from_u32s(571747112, 1341614516, 527459036, 502485479),
            qm31_from_u32s(772972254, 1744267640, 728785568, 502485459),
            qm31_from_u32s(840081433, 1878485368, 795894432, 502485459),
            qm31_from_u32s(638753896, 1475832184, 594567840, 502485459),
            qm31_from_u32s(705863075, 1610049912, 661676704, 502485459),
            qm31_from_u32s(504535538, 1207396728, 460350112, 502485459),
            qm31_from_u32s(571644717, 1341614456, 527458976, 502485459),
            qm31_from_u32s(370317180, 938961272, 326132384, 502485459),
            qm31_from_u32s(437426359, 1073179000, 393241248, 502485459),
            qm31_from_u32s(1309845686, 670525817, 1265656481, 502485459),
            qm31_from_u32s(1376954865, 804743545, 1332765345, 502485459),
            qm31_from_u32s(403859967, 1073149729, 393211977, 502475702),
            qm31_from_u32s(470969146, 1207367457, 460320841, 502475702),
            qm31_from_u32s(538078325, 1341585185, 527429705, 502475702),
            qm31_from_u32s(605187504, 1475802913, 594538569, 502475702),
            qm31_from_u32s(672296683, 1610020641, 661647433, 502475702),
            qm31_from_u32s(739405862, 1744238369, 728756297, 502475702),
            qm31_from_u32s(806515041, 1878456097, 795865161, 502475702),
            qm31_from_u32s(873624220, 2012673825, 862974025, 502475702),
            qm31_from_u32s(940733399, 2146891553, 930082889, 502475702),
            qm31_from_u32s(1007842578, 133625634, 997191754, 502475702),
            qm31_from_u32s(1880364300, 1878456158, 1869607046, 502475722),
            qm31_from_u32s(1813255121, 1744238430, 1802498182, 502475722),
            qm31_from_u32s(1746145942, 1610020702, 1735389318, 502475722),
            qm31_from_u32s(1679036763, 1475802974, 1668280454, 502475722),
            qm31_from_u32s(1317369, 267843424, 2138042503, 502475722),
            qm31_from_u32s(2081691837, 133625695, 2070933639, 502475722),
            qm31_from_u32s(2014582658, 2146891614, 2003824774, 502475722),
            qm31_from_u32s(1947473479, 2012673886, 1936715910, 502475722),
            qm31_from_u32s(1343490868, 804714334, 1332736134, 502475722),
            qm31_from_u32s(1276381689, 670496606, 1265627270, 502475722),
            qm31_from_u32s(1209374905, 536278938, 1198518466, 502475742),
            qm31_from_u32s(1276484084, 670496666, 1265627330, 502475742),
            qm31_from_u32s(1075156547, 267843482, 1064300738, 502475742),
            qm31_from_u32s(1142265726, 402061210, 1131409602, 502475742),
            qm31_from_u32s(940938189, 2146891673, 930083009, 502475742),
            qm31_from_u32s(1008047368, 133625754, 997191874, 502475742),
            qm31_from_u32s(806719831, 1878456217, 795865281, 502475742),
            qm31_from_u32s(873829010, 2012673945, 862974145, 502475742),
            qm31_from_u32s(1746248337, 1610020762, 1735389378, 502475742),
            qm31_from_u32s(1813357516, 1744238490, 1802498242, 502475742),
            qm31_from_u32s(538385510, 1341585365, 527429885, 502475762),
            qm31_from_u32s(471276331, 1207367637, 460321021, 502475762),
            qm31_from_u32s(672603868, 1610020821, 661647613, 502475762),
            qm31_from_u32s(605494689, 1475803093, 594538749, 502475762),
            qm31_from_u32s(806822226, 1878456277, 795865341, 502475762),
            qm31_from_u32s(739713047, 1744238549, 728756477, 502475762),
        ];
        let interaction_columns = [
            qm31_from_u32s(1005168032, 79980996, 1847888101, 1941984119),
            qm31_from_u32s(1072277211, 214198724, 1914996965, 1941984119),
            qm31_from_u32s(1139386390, 348416452, 1982105829, 1941984119),
            qm31_from_u32s(1206495569, 482634180, 2049214693, 1941984119),
            qm31_from_u32s(736731316, 1690593731, 1579452644, 1941984119),
            qm31_from_u32s(803840495, 1824811459, 1646561508, 1941984119),
            qm31_from_u32s(870949674, 1959029187, 1713670372, 1941984119),
            qm31_from_u32s(938058853, 2093246915, 1780779236, 1941984119),
            qm31_from_u32s(1542041464, 1153722820, 237275366, 1941984120),
            qm31_from_u32s(1609150643, 1287940548, 304384230, 1941984120),
            qm31_from_u32s(1577898798, 106101108, 1738096752, 1261630210),
            qm31_from_u32s(1510789619, 2119367027, 1670987887, 1261630210),
            qm31_from_u32s(1443680440, 1985149299, 1603879023, 1261630210),
            qm31_from_u32s(1376571261, 1850931571, 1536770159, 1261630210),
            qm31_from_u32s(1309462082, 1716713843, 1469661295, 1261630210),
            qm31_from_u32s(1242352903, 1582496115, 1402552431, 1261630210),
        ];
        let component_data = TestComponentData::from_values(
            &mut context,
            &trace_columns,
            &interaction_columns,
            qm31_from_u32s(1115374022, 1127856551, 489657863, 643630026),
            32768,
        );
        let random_coeff =
            context.new_var(qm31_from_u32s(474642921, 876336632, 1911695779, 974600512));
        let interaction_elements = [
            context.new_var(qm31_from_u32s(445623802, 202571636, 1360224996, 131355117)),
            context.new_var(qm31_from_u32s(476823935, 939223384, 62486082, 122423602)),
        ];
        let preprocessed_columns = HashMap::from([
            (
                PreProcessedColumnId { id: "sha256_rounds_k_lo_0".to_owned() },
                context.constant(qm31_from_u32s(240742020, 1018116943, 1461734188, 356197054)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_k_hi_0".to_owned() },
                context.constant(qm31_from_u32s(1073319283, 163859966, 1010130415, 339880191)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_k_lo_1".to_owned() },
                context.constant(qm31_from_u32s(173632841, 883899215, 1394625324, 356197054)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_k_hi_1".to_owned() },
                context.constant(qm31_from_u32s(1006210104, 29642238, 943021551, 339880191)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_k_lo_2".to_owned() },
                context.constant(qm31_from_u32s(374960378, 1286552399, 1595951916, 356197054)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_k_hi_2".to_owned() },
                context.constant(qm31_from_u32s(939100925, 2042908157, 875912686, 339880191)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_k_lo_3".to_owned() },
                context.constant(qm31_from_u32s(307851199, 1152334671, 1528843052, 356197054)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_k_hi_3".to_owned() },
                context.constant(qm31_from_u32s(871991746, 1908690429, 808803822, 339880191)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_in_addr_0".to_owned() },
                context.constant(qm31_from_u32s(1372978253, 1855768486, 1641865701, 1070822922)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_in_addr_1".to_owned() },
                context.constant(qm31_from_u32s(1305869074, 1721550758, 1574756837, 1070822922)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_in_addr_2".to_owned() },
                context.constant(qm31_from_u32s(1507196611, 2124203942, 1776083429, 1070822922)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_in_addr_3".to_owned() },
                context.constant(qm31_from_u32s(1440087432, 1989986214, 1708974565, 1070822922)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_in_addr_4".to_owned() },
                context.constant(qm31_from_u32s(1641414969, 245155751, 1910301158, 1070822922)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_in_addr_5".to_owned() },
                context.constant(qm31_from_u32s(1574305790, 110938023, 1843192294, 1070822922)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_in_addr_6".to_owned() },
                context.constant(qm31_from_u32s(1775633327, 513591207, 2044518886, 1070822922)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_in_addr_7".to_owned() },
                context.constant(qm31_from_u32s(1708524148, 379373479, 1977410022, 1070822922)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_w_addr_0".to_owned() },
                context.constant(qm31_from_u32s(24032178, 1751675647, 1530857528, 2038281853)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_w_addr_1".to_owned() },
                context.constant(qm31_from_u32s(2104406646, 1617457918, 1463748664, 2038281853)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_w_addr_2".to_owned() },
                context.constant(qm31_from_u32s(2037297467, 1483240190, 1396639800, 2038281853)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_w_addr_3".to_owned() },
                context.constant(qm31_from_u32s(1970188288, 1349022462, 1329530936, 2038281853)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_out_addr_0".to_owned() },
                context.constant(qm31_from_u32s(1822675879, 1277820228, 1500899201, 1468141765)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_multiplicity".to_owned() },
                context.constant(qm31_from_u32s(1040077849, 417007543, 448041051, 595039864)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_out_addr_1".to_owned() },
                context.constant(qm31_from_u32s(1889785058, 1412037956, 1568008065, 1468141765)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_out_addr_2".to_owned() },
                context.constant(qm31_from_u32s(1956894237, 1546255684, 1635116929, 1468141765)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_out_addr_3".to_owned() },
                context.constant(qm31_from_u32s(2024003416, 1680473412, 1702225793, 1468141765)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_out_addr_4".to_owned() },
                context.constant(qm31_from_u32s(1554239163, 740949316, 1232463745, 1468141765)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_out_addr_5".to_owned() },
                context.constant(qm31_from_u32s(1621348342, 875167044, 1299572609, 1468141765)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_out_addr_6".to_owned() },
                context.constant(qm31_from_u32s(1688457521, 1009384772, 1366681473, 1468141765)),
            ),
            (
                PreProcessedColumnId { id: "sha256_rounds_state_out_addr_7".to_owned() },
                context.constant(qm31_from_u32s(1755566700, 1143602500, 1433790337, 1468141765)),
            ),
        ]);
        let public_params = HashMap::from([]);
        let mut accumulator = CompositionConstraintAccumulator::new(
            &mut context,
            preprocessed_columns,
            public_params,
            random_coeff,
            interaction_elements,
        );
        component.evaluate(&mut context, &component_data, &mut accumulator);
        let claimed_sum =
            context.new_var(qm31_from_u32s(1398335417, 314974026, 1722107152, 821933968));
        accumulator.finalize_logup_in_pairs(
            &mut context,
            <TestComponentData as ComponentDataTrait<QM31>>::interaction_columns(&component_data),
            &component_data,
            claimed_sum,
        );

        let result = accumulator.finalize();
        let result_value = context.get(result);
        assert_eq!(result_value, SHA_256_ROUNDS_SAMPLE_EVAL_RESULT)
    }
}
