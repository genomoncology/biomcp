use biomcp_fetch::Fetch;
use std::time::Duration;
/// Shared transport, command budget and outgoing-only source contact.
#[derive(Debug)]
pub struct Ctx<'a> {
    /// Optional outgoing-only NCBI contact.
    pub ncbi_email: Option<biomcp_fetch::Secret>,
    /// Shared checked transport.
    pub fetch: &'a Fetch,
    /// Absolute command budget shared by source legs.
    pub budget: Duration,
    /// Bypass cached reads on this request only.
    pub fresh: bool,
    /// Most names one search may send for a drug.
    pub drug_name_limit: usize,
    /// Longest a search spends resolving a drug name before it falls back and says so (1420).
    pub drug_name_lookup: Duration,
    /// Most escaped bytes of label section text one reply returns, across all its sections.
    pub label_bytes: usize,
    /// Most serialized item bytes one multi-trial `get trial` reply returns before paginating.
    pub trial_batch_bytes: usize,
    /// Longest wait for each VariantValidator call of the transcript-fit check.
    pub fit_deadline: Duration,
}
impl<'a> Ctx<'a> {
    /// The same context with what is left of a command's budget, for a command it runs.
    pub(crate) fn within(&self, budget: Duration) -> Ctx<'a> {
        Ctx {
            fetch: self.fetch,
            // Source credentials remain in the borrowed Fetch; no nested command contacts NCBI.
            ncbi_email: None,
            budget,
            fresh: self.fresh,
            drug_name_limit: self.drug_name_limit,
            drug_name_lookup: self.drug_name_lookup,
            label_bytes: self.label_bytes,
            trial_batch_bytes: self.trial_batch_bytes,
            fit_deadline: self.fit_deadline,
        }
    }
}
/// Default for [`Ctx::drug_name_limit`].
pub const DRUG_NAME_LIMIT: usize = 30;
/// Default for [`Ctx::drug_name_lookup`]: 8 of the default 20-second command budget, the PM
/// ruling of 2026-12-08 for 1420. Resolving a common name through the get drug record took
/// 6.6 to 9.6 seconds live on 2026-12-08.
pub const DRUG_NAME_LOOKUP: Duration = Duration::from_secs(8);
/// Default for [`Ctx::label_bytes`]: amended on 2026-12-15 (ticket 1535, revisiting 0884)
/// from 28 KiB to 16 KiB so default label replies (text plus envelope, identity and next step)
/// stay below typical ~20.5 KiB MCP client truncation caps. One reply shares it across the
/// label sections it names; remaining fragments stay reachable via `section_offset`.
pub const LABEL_BYTES: usize = 16 * 1024;
/// The PM ruling of 2026-11-13 allows label section text up to 32 KiB a reply when configured.
pub const MAX_LABEL_BYTES: usize = 32 * 1024;
/// Default for [`Ctx::trial_batch_bytes`] over MCP: 16 KiB of serialized trial items keeps
/// multi-trial `get trial` replies (items plus envelope, notices and next step) under ~18 KiB,
/// below typical ~20.5 KiB MCP client truncation caps (ticket 1535).
pub const TRIAL_BATCH_BYTES: usize = 16 * 1024;
/// Default for [`Ctx::trial_batch_bytes`] on the command line: 40 KiB of serialized trial items
/// fits within shell agent read limits (~50 KB) while returning full batches in one call (ticket 1585).
pub const CLI_TRIAL_BATCH_BYTES: usize = 40 * 1024;
/// Lowest accepted value for `trial_batch_bytes` in `config.json`.
pub const MIN_TRIAL_BATCH_BYTES: usize = 4 * 1024;
/// Highest accepted value for `trial_batch_bytes` in `config.json`.
pub const MAX_TRIAL_BATCH_BYTES: usize = 256 * 1024;
/// Default serialized item byte limit for multi-drug `get drug` replies over MCP: 16 KiB keeps
/// batched replies (items plus envelope, notices and next step) under ~18 KiB, below typical
/// ~20.5 KiB MCP client truncation caps (ticket 1539).
pub const DRUG_BATCH_BYTES: usize = 16 * 1024;
/// Default serialized item byte limit for multi-drug `get drug` replies on the command line:
/// 40 KiB fits within shell agent read limits (~50 KB) while returning full batches in one call
/// (ticket 1585).
pub const CLI_DRUG_BATCH_BYTES: usize = 40 * 1024;
/// Lowest accepted value for `drug_batch_bytes` in `config.json`.
pub const MIN_DRUG_BATCH_BYTES: usize = 4 * 1024;
/// Highest accepted value for `drug_batch_bytes` in `config.json`.
pub const MAX_DRUG_BATCH_BYTES: usize = 256 * 1024;
/// Default for [`Ctx::fit_deadline`], the limit for each VariantValidator call of the fit
/// check: the transcript list, then each group of up to 20 transcripts. Measured 2026-11-13:
/// the transcript list took at most 1.46 s; a fit query on 20 transcripts of CAMK2D, ANK2 or
/// TPM1 took at most 3.59 s, and on all of SCN1A's 14 other NM_ transcripts 2.48 s. The
/// slowest group plus one second of VariantValidator's request pacing is 4.6 s; 8 s leaves
/// room for the service running slower under load, as when CAMK2D's 47 transcripts took
/// 7.7 s in one run and 25.2 s in another (job j39842). When nothing can answer, the service
/// may instead fail after about 60 s (sdlc/tickets/0892-transcript-fit-is-quick-and-leads-on.md).
pub const FIT_DEADLINE: Duration = Duration::from_secs(8);
