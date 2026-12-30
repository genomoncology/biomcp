//! Names that open another record than their own: a brand MyChem lists only as products of
//! one ingredient opens that ingredient's record (1405); a biologic's FDA name for one maker's
//! product opens its molecule's record; a development code typed without its hyphen opens the
//! record the hyphenated code opens (1420 review).
use super::header::header_mut;
use super::name_pages;
use super::named::{Rank, resolve_parts_from, unsettled_reason};
use crate::{Ctx, Outcome};
use biodata::Text;
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, DrugSource, Request, Source, Status, StepKind,
};

/// The record the hyphenated form of a typed development code opens, named for the typed
/// code, when it opens one.
fn as_code(cx: &Ctx<'_>, queries: &[DrugGet]) -> Option<Vec<Outcome>> {
    let query = queries.first()?;
    let typed = query.input().as_str();
    let code = Text::new(&hyphenated(typed)?).ok()?;
    // The full get drug path, so the hyphenated code opens what typing it opens.
    let renamed = queries
        .iter()
        .map(|q| q.with_name(code.clone()).ok())
        .collect::<Option<Vec<DrugGet>>>()?;
    let found = crate::drug::get_parts(cx, &renamed);
    // The hyphenated code must open a record; a partial one keeps its own reason for partial.
    if !found
        .iter()
        .all(|out| matches!(out.status(), Status::Complete | Status::Partial))
    {
        return None;
    }
    let reason = format!("MyChem states the code {typed} only as {code}; this is its record.");
    Some(
        found
            .into_iter()
            .map(|mut out| {
                if let Some(resolution) =
                    header_mut(&mut out.body).and_then(|header| header.name_resolution.as_mut())
                {
                    resolution.input = query.input().clone();
                    let own = resolution.reason.take();
                    resolution.reason = Some(match own {
                        Some(own) => format!("{reason} {own}").into(),
                        None => reason.clone().into(),
                    });
                }
                out
            })
            .collect(),
    )
}

/// A typed code that opened no native record, as STI571 does, opens the record its hyphenated
/// form names (1420 review); `None` when the code has no such form or that form opens nothing.
pub(in crate::drug) fn coded(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    found: &[Outcome],
) -> Option<Vec<Outcome>> {
    if !found.iter().all(|out| out.status() == Status::Absent) {
        return None;
    }
    as_code(cx, queries)
}

/// A development code's hyphenated form: letters, then digits and at most one letter, as
/// STI-571 for STI571 and MK-3475 for MK3475.
fn hyphenated(code: &str) -> Option<String> {
    let split = code.find(|c: char| c.is_ascii_digit())?;
    let (letters, rest) = code.split_at(split);
    let digits = rest.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let code_like = (2..=5).contains(&letters.len())
        && letters.chars().all(|c| c.is_ascii_alphabetic())
        && digits.len() >= 2
        && digits.chars().all(|c| c.is_ascii_digit())
        && rest.len() - digits.len() <= 1;
    code_like.then(|| format!("{letters}-{rest}"))
}

/// Read the ingredient's record when the name found only products of one ingredient.
pub(super) fn as_ingredient_parts(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    mychem: Option<&name_pages::MychemNames>,
    candidates: &[(Rank, DrugHeader)],
    unsettled: &mut bool,
) -> Option<Vec<Outcome>> {
    let query = queries.first()?;
    let ingredient = mychem?.product_ingredient()?;
    // A biologic's FDA name for one maker's product reaches its molecule's record (1420 review).
    if let Some(core) = biologic_core(&ingredient) {
        let mut molecule = false;
        let outs = renamed_parts(cx, queries, core, &mut molecule)?;
        if outs.iter().all(|out| opened_drug(out, core)) {
            *unsettled |= molecule;
            let named = Named::Biologic {
                ingredient: &ingredient,
                core,
            };
            return Some(
                outs.into_iter()
                    .map(|out| as_ingredient(cx, query, named, candidates, out))
                    .collect(),
            );
        }
    }
    if DrugNameMatch::same_identity(&ingredient, query.input().as_str()) {
        return None;
    }
    let outs = renamed_parts(cx, queries, &ingredient, unsettled)?;
    Some(
        outs.into_iter()
            .map(|out| as_ingredient(cx, query, Named::Ingredient(&ingredient), candidates, out))
            .collect(),
    )
}

/// Resolve a drug name directly against its source without product or combination fallbacks.
pub(in crate::drug) fn get_direct_with_name_state(
    cx: &Ctx<'_>,
    query: &DrugGet,
) -> (Outcome, bool) {
    let mut unsettled = false;
    let mut out = resolve_parts_from(
        cx,
        std::slice::from_ref(query),
        &mut unsettled,
        false,
        &mut Default::default(),
    )
    .0;
    let out = out.pop().unwrap_or_else(|| {
        crate::status::empty(biomcp_types::ReplyData::Usage(
            biomcp_types::UsageError::argument("input".into()),
        ))
    });
    (out, unsettled)
}

/// Every part of the query, asked by another name, without a second product redirect.
pub(super) fn renamed_parts(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    name: &str,
    unsettled: &mut bool,
) -> Option<Vec<Outcome>> {
    let name = Text::new(name).ok()?;
    let renamed = queries
        .iter()
        .map(|q| q.with_name(name.clone()).ok())
        .collect::<Option<Vec<DrugGet>>>()?;
    Some(resolve_parts_from(cx, &renamed, unsettled, false, &mut Default::default()).0)
}

/// Whether a reply opened a record whose own name is `name`.
pub(super) fn opened_drug(out: &Outcome, name: &str) -> bool {
    let mut body = out.body.clone();
    header_mut(&mut body)
        .and_then(|header| header.name.as_ref())
        .is_some_and(|own| DrugNameMatch::same_identity(own.as_str(), name))
}

/// The molecule of a biologic's FDA name for one maker's product: the core name without the
/// four-letter suffix or three-letter prefix the FDA adds to tell products apart, as infliximab
/// for infliximab-dyyb, trastuzumab deruxtecan for fam-trastuzumab deruxtecan-nxki and
/// trastuzumab emtansine for ado-trastuzumab emtansine. Only a source's ingredient name
/// reaches this, never a brand, so a brand such as Ortho-Cept is not read as one.
fn biologic_core(name: &str) -> Option<&str> {
    let lower = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase());
    let core = match name.rsplit_once('-') {
        Some((core, suffix)) if suffix.len() == 4 && lower(suffix) => core,
        _ => name,
    };
    let core = match core.split_once('-') {
        Some((prefix, rest)) if prefix.len() == 3 && lower(prefix) => rest,
        _ => core,
    };
    (core != name && core.len() >= 5 && !core.contains('-')).then_some(core)
}

/// How the product's ingredient names the record opened in its place.
#[derive(Clone, Copy)]
enum Named<'a> {
    /// The ingredient's own record.
    Ingredient(&'a str),
    /// A biologic's FDA name for one maker's product, and its molecule.
    Biologic { ingredient: &'a str, core: &'a str },
}

/// Name the typed brand on the ingredient's card, say why it opened, and offer each product.
/// A record that is another product, not the ingredient itself, leaves the reply partial.
fn as_ingredient(
    cx: &Ctx<'_>,
    query: &DrugGet,
    named: Named<'_>,
    products: &[(Rank, DrugHeader)],
    mut out: Outcome,
) -> Outcome {
    let typed = query.input().as_str();
    let ids: Vec<String> = products.iter().map(|(_, p)| p.id.to_string()).collect();
    let mut other_product = None;
    if let Some(header) = header_mut(&mut out.body)
        && let Some(resolution) = header.name_resolution.as_mut()
    {
        resolution.input = query.input().clone();
        resolution.basis = DrugNameMatch::Brand;
        let reason = match named {
            Named::Ingredient(ingredient) => {
                let own = header.identity.name.as_ref().map(|name| name.to_string());
                other_product = own.filter(|own| {
                    ![ingredient, typed]
                        .iter()
                        .any(|name| DrugNameMatch::same_identity(own, name))
                });
                match &other_product {
                    None => format!(
                        "MyChem lists {typed} only as products of one ingredient, {ingredient}, \
                         so this is {ingredient}'s drug record, as `get drug {ingredient}` \
                         gives; the product records are {}.",
                        ids.join(", ")
                    ),
                    Some(own) => format!(
                        "MyChem lists {typed} only as products of one ingredient, {ingredient}, \
                         and has no drug record of {ingredient} itself; this record is another \
                         product of it, {own}. The product records are {}.",
                        ids.join(", ")
                    ),
                }
            }
            Named::Biologic { ingredient, core } => format!(
                "MyChem lists {typed} only as products of {ingredient}, the FDA's name for \
                 {core} with the prefix or suffix that tells one product apart, not another \
                 molecule. So this is {core}'s drug record, as `get drug {core}` gives; the \
                 product records are {}.",
                ids.join(", ")
            ),
        };
        resolution.reason = Some(reason.into());
    }
    if other_product.is_some() {
        unsettled_reason(&mut out);
    }
    let mut reads = Vec::new();
    for (_, product) in products.iter().take(5) {
        if let Some(get) = crate::next::checked(
            DrugGet::new(product.id.clone(), DrugSource::Mychem),
            Source::Mychem,
            &mut out.problems,
        ) {
            reads.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::Mychem],
                Request::GetDrug(get),
                cx.fresh,
            ));
        }
    }
    out.next.extend(reads);
    out
}
