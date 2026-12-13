use std::sync::OnceLock;

use circuit_cairo_verifier::verify::CairoVerifierConfig;
use circuit_common::finalize::pad_context;
use circuit_prover::prover::CircuitProver;
use circuits::context::FinalizedContext;
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
use stwo_cairo_prover::prover::CairoProver;

/// What a recursive prover keeps between proofs: the Cairo prover, the Cairo verifier config and
/// the verifier circuit's prover. The two provers share one set of twiddles and one column pool.
///
/// Every cache starts empty and the first proof fills it. That binds the instance to the first
/// proof's program, Cairo prover parameters, lifting size and verifier circuit, so share one
/// instance only among proofs that agree on all four.
///
/// Each proof must use the caches in this order:
/// - It makes its Cairo proof with `cairo_prover`.
/// - It gets the verifier config from `get_or_init_cairo_verifier_config`. The first proof computes
///   the config from its Cairo proof.
/// - It builds the verifier circuit from that config and passes the circuit to
///   `get_or_init_circuit_prover`.
///
/// A later proof panics if it changes the preprocessed trace variant, the lifting size, the Cairo
/// blowup factor, `store_polynomials_coefficients` or the circuit FRI parameters.
///
/// Note that the program is not compared, so a later proof can be of another program than the
/// first. In such a case the cached verifier config still holds the first program, and the
/// verifier circuit built from it rejects the later Cairo proof. Callers check the circuit before
/// proving it, so they fail there and no proof comes out for the wrong program.
#[derive(Default)]
pub struct RecursiveProverPrecomputes {
    cairo_prover: CairoProver<Blake2sMerkleChannel>,
    cairo_verifier_config: OnceLock<CairoVerifierConfig>,
    circuit_prover: OnceLock<CircuitProver<Blake2sMerkleChannel>>,
}

impl RecursiveProverPrecomputes {
    /// The prover of the Cairo runs.
    pub(crate) fn cairo_prover(&self) -> &CairoProver<Blake2sMerkleChannel> {
        &self.cairo_prover
    }

    /// The config of the Cairo verifier circuit.
    ///
    /// The first call computes it with `init`. Later calls return that config and do not run
    /// their `init`.
    ///
    /// Build every verifier circuit from this config, so each one is the circuit the cached
    /// circuit prover proves.
    pub(crate) fn get_or_init_cairo_verifier_config(
        &self,
        init: impl FnOnce() -> CairoVerifierConfig,
    ) -> &CairoVerifierConfig {
        self.cairo_verifier_config.get_or_init(init)
    }

    /// The prover of the verifier circuit, on the Cairo prover's twiddles and column pool.
    ///
    /// `context` must be a circuit built from the config that
    /// [`Self::get_or_init_cairo_verifier_config`] returns.
    ///
    /// The first call builds the prover from `context` under `fri_params`. Later calls return that
    /// prover and panic if their `fri_params` differ from the first call's.
    ///
    /// Every call pads `context` with [`pad_context`], as building the prover does. Padding adds
    /// variables, so a later context needs it to hold the values the cached circuit expects.
    pub(crate) fn get_or_init_circuit_prover(
        &self,
        context: &mut FinalizedContext<QM31>,
        fri_params: FriParams,
    ) -> &CircuitProver<Blake2sMerkleChannel> {
        // Building the prover pads the first call's context. Later calls skip the build.
        pad_context(context);
        let prover = self.circuit_prover.get_or_init(|| {
            CircuitProver::with_caches(context, fri_params, self.cairo_prover.caches.clone())
        });
        assert_eq!(
            prover.pcs_config().fri_params,
            fri_params,
            "Cannot use one RecursiveProverPrecomputes with multiple circuit FRI params"
        );
        prover
    }
}
