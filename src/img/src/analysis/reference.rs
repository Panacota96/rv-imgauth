//! Comparison of an item with reference images known to come from the claimed device/app.
//!
//! Properties (each rendered as text; "none" when absent):
//! format; quantization tables (SHA-256 via `qt::fingerprint`); Huffman tables (SHA-256 of class, id, counts,
//! symbols in file order); marker sequence (marker names only, so APPn payload sizes do not matter); EXIF tag
//! set of the IFD0 and Exif groups (names) and its size; MakerNote presence; thumbnail presence and size;
//! resolution and aspect ratio (orientation-insensitive: long × short side, so portrait and landscape shots of
//! one camera agree); ICC profile hash; chroma subsampling; PNG chunk sequence (consecutive IDAT collapsed);
//! HEIF item types.
//!
//! When some references are in the item's file format, the item is compared with those only. A property is
//! compared only when ALL of them give the same value for it (a property that varies within the reference set
//! says nothing) and it applies to the item. An item in another file format than every reference
//! gets REFERENCE_FORMAT_DIFFERS {n, item, reference} (info), and only the properties both formats can hold are
//! compared: a conversion changes the format, so the format alone is no inconsistency. Results: REFERENCE_INCONSISTENT {n, differences}
//! ("property: item X vs reference Y", joined by "; ") or REFERENCE_CONSISTENT {n, compared} (the properties
//! that agree); both also say how many properties vary and how many references are in another format, because
//! "consistent" says little when most properties were not compared. A damaged reference must not get here: what
//! it lacks would make properties "vary" (`unusable`). Limits (Mullan, Riess & Freiling, DFRWS EU 2019): settings, firmware and apps
//! change these properties on the same device, and many devices share them; a difference does not exclude the
//! device and agreement does not prove it. Huffman tables are weakly discriminative.

use super::qt;
use super::util::sha256_hex;
use crate::model::{Format, ParsedImage, Signal};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

fn thumb_size(t: &[u8]) -> Option<(usize, usize)> {
    use zune_jpeg::zune_core::options::DecoderOptions;
    let mut d = zune_jpeg::JpegDecoder::new_with_options(
        t,
        DecoderOptions::default().set_use_unsafe(false),
    );
    d.decode_headers().ok()?;
    d.info().map(|i| (i.width as usize, i.height as usize))
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn exif_tags(p: &ParsedImage) -> BTreeSet<String> {
    p.metadata
        .tags
        .iter()
        .filter(|t| t.group == "IFD0" || t.group == "Exif")
        .map(|t| format!("{}:{}", t.group, t.name))
        .collect()
}

/// (property name, value) for one image; None when the property does not apply.
fn properties(p: &ParsedImage) -> Vec<(&'static str, Option<String>)> {
    let j = p.jpeg.as_ref();
    let (long, short) = (p.width.max(p.height) as u64, p.width.min(p.height) as u64);
    let g = gcd(long, short).max(1);
    vec![
        ("format", Some(p.format.name().to_string())),
        (
            "quantization tables",
            j.map(|j| qt::fingerprint(j).map_or("none".into(), |f| f.sha256)),
        ),
        (
            "Huffman tables",
            j.map(|j| {
                let mut b = Vec::new();
                for t in &j.huffman {
                    b.extend_from_slice(&[t.class, t.id]);
                    b.extend_from_slice(&t.counts);
                    b.extend_from_slice(&t.symbols);
                }
                if j.huffman.is_empty() {
                    "none".into()
                } else {
                    sha256_hex(&b)
                }
            }),
        ),
        ("marker sequence", j.map(|j| j.markers.join(","))),
        (
            "EXIF tag set",
            (p.format != Format::Unknown).then(|| {
                let t = exif_tags(p);
                t.into_iter().collect::<Vec<_>>().join(",")
            }),
        ),
        ("EXIF tag count", Some(exif_tags(p).len().to_string())),
        (
            "MakerNote",
            Some(
                if p.metadata.makernote_present {
                    "present"
                } else {
                    "absent"
                }
                .into(),
            ),
        ),
        (
            "thumbnail",
            Some(match p.thumbnail.as_deref() {
                None => "none".into(),
                Some(t) => thumb_size(t)
                    .map_or("present (undecodable)".into(), |(w, h)| format!("{w}x{h}")),
            }),
        ),
        ("resolution", (long > 0).then(|| format!("{long}x{short}"))),
        (
            "aspect ratio",
            (long > 0 && short > 0).then(|| format!("{}:{}", long / g, short / g)),
        ),
        (
            "ICC profile",
            Some(
                p.metadata
                    .icc_sha256
                    .clone()
                    .unwrap_or_else(|| "none".into()),
            ),
        ),
        ("chroma subsampling", j.map(|j| j.subsampling.clone())),
        (
            "PNG chunk sequence",
            p.png.as_ref().map(|q| {
                let mut v: Vec<&str> = Vec::new();
                for c in &q.chunks {
                    if v.last() != Some(&c.as_str()) || c != "IDAT" {
                        v.push(c);
                    }
                }
                v.join(",")
            }),
        ),
        (
            "HEIF item types",
            p.heif.as_ref().map(|h| {
                let mut t: Vec<&str> = h.items.iter().map(|i| i.item_type.as_str()).collect();
                t.sort_unstable();
                t.join(",")
            }),
        ),
    ]
}

/// Short rendering of a value for the report (hashes and long lists abbreviated).
fn show(name: &str, v: &str, other: &str) -> String {
    match name {
        "quantization tables" | "Huffman tables" | "ICC profile" if v.len() == 64 => {
            format!("{}…", &v[..12])
        }
        "EXIF tag set" | "marker sequence" | "PNG chunk sequence" | "HEIF item types" => {
            let a: BTreeSet<&str> = v.split(',').filter(|s| !s.is_empty()).collect();
            let b: BTreeSet<&str> = other.split(',').filter(|s| !s.is_empty()).collect();
            let only: Vec<&str> = a.difference(&b).copied().collect();
            if only.is_empty() && a == b {
                format!("same items in another order ({})", a.len())
            } else if only.is_empty() {
                format!("{} items, none extra", a.len())
            } else {
                format!(
                    "{} items incl. {}",
                    a.len(),
                    only.iter().take(6).copied().collect::<Vec<_>>().join(",")
                )
            }
        }
        _ => v.to_string(),
    }
}

/// One row of the reference comparison table (for the report and the viewer).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReferenceRow {
    pub property: String,
    /// "consistent", "inconsistent", "other_format" (the format row, when the item is in another format than
    /// every reference), "varies" (the references disagree among themselves: not compared) or
    /// "not_applicable" (the property does not apply to the item or to the references).
    pub status: String,
    /// The item's value and the reference value(s), shortened as in the finding text.
    pub item: String,
    pub reference: String,
    /// The value of each reference image, in the order given (shortened like `reference`).
    pub per_reference: Vec<String>,
}

/// How the oddities of a complete HEIF file begin. Any other anomaly, also one added later, means that a part of the
/// file is missing or was not read.
const HEIF_COMPLETE: [&str; 6] = [
    "the primary item is marked hidden",
    "the meta handler is ",
    "the grid output is ",
    "grid tiles differ in size ",
    "the thumbnail item ",
    "item extents overlap ",
];

/// Whether every anomaly in `problems` (joined with "; ") is an oddity of a complete file.
fn heif_is_complete(problems: &str) -> bool {
    let mut parts = problems.split("; ");
    while let Some(part) = parts.next() {
        if !HEIF_COMPLETE.iter().any(|t| part.starts_with(t)) {
            return false;
        }
        if part.starts_with("grid tiles differ in size ") {
            parts.next(); // this text has a "; " of its own
        }
    }
    true
}

/// Why an image cannot serve as a reference: its missing parts would make properties of the set "vary", or be
/// "absent in both", and so hide real differences.
pub fn unusable(p: &ParsedImage) -> Option<String> {
    // The parsers keep damage as texts; `metadata` turns them into the signal every item gets.
    let damage = crate::parse::signals::metadata(p)
        .into_iter()
        .chain(p.signals.iter().cloned())
        .find(|s| match s.code.as_str() {
            "FILE_STRUCTURE_DAMAGED" => true,
            "HEIF_STRUCTURE_ANOMALY" => s
                .params
                .get("problems")
                .is_none_or(|p| !heif_is_complete(p)),
            _ => false,
        });
    if let Some(s) = damage {
        return Some(s.params.get("problems").cloned().unwrap_or_default());
    }
    // A whole EXIF block that cannot be read, not one odd tag in it.
    if let Some(e) = p.metadata.problems.iter().find(|e| {
        (e.starts_with("EXIF (") && e.contains("could not be read"))
            || e.starts_with("HEIF: the Exif item")
    }) {
        return Some(e.clone());
    }
    (p.width == 0 || p.height == 0).then(|| "no image size".to_string())
}

/// The references the item is compared with: those in its file format, or all of them when there is none.
pub fn compared_with<'a>(
    item: &ParsedImage,
    references: &'a [ParsedImage],
) -> Vec<&'a ParsedImage> {
    let same: Vec<_> = references
        .iter()
        .filter(|r| r.format == item.format)
        .collect();
    if same.is_empty() {
        references.iter().collect()
    } else {
        same
    }
}

/// Every property, compared as described in the module documentation. Empty without references.
pub fn table(item: &ParsedImage, references: &[ParsedImage]) -> Vec<ReferenceRow> {
    if references.is_empty() {
        return vec![];
    }
    let mine = properties(item);
    let all: Vec<_> = references.iter().map(properties).collect();
    let references = compared_with(item, references);
    let refs: Vec<_> = references.iter().map(|r| properties(r)).collect();
    let other_format = references.iter().all(|r| r.format != item.format);
    // Across formats, two EXIF thumbnails compare; the thumbnail of a HEIF file is an image item instead, and a
    // conversion may leave the thumbnail out.
    let heif = |p: &ParsedImage| p.heif.is_some();
    let any_heif = heif(item) || references.iter().any(|r| heif(r));
    let mut rows = Vec::new();
    for (k, (name, value)) in mine.iter().enumerate() {
        let per_reference: Vec<String> = all
            .iter()
            .map(|r| {
                let v = r[k].1.clone().unwrap_or_else(|| "\u{2014}".into());
                let other = value.clone().unwrap_or_default();
                show(name, &v, &other)
            })
            .collect();
        let row = |status: &str, item: String, reference: String| ReferenceRow {
            property: name.to_string(),
            status: status.into(),
            item,
            reference,
            per_reference: per_reference.clone(),
        };
        let first = &refs[0][k].1;
        let (Some(value), Some(rv)) = (value, first) else {
            rows.push(row(
                "not_applicable",
                value.clone().unwrap_or_else(|| "\u{2014}".into()),
                first.clone().unwrap_or_else(|| "\u{2014}".into()),
            ));
            continue;
        };
        if other_format && *name == "format" {
            let mut formats: Vec<&str> = references.iter().map(|r| r.format.name()).collect();
            formats.sort_unstable();
            formats.dedup();
            rows.push(row("other_format", value.clone(), formats.join(", ")));
            continue;
        }
        if other_format
            && *name == "thumbnail"
            && (any_heif
                || value == "none"
                || refs.iter().any(|r| r[k].1.as_deref() == Some("none")))
        {
            rows.push(row(
                "not_applicable",
                show(name, value, rv),
                show(name, rv, value),
            ));
            continue;
        }
        if !refs.iter().all(|r| r[k].1.as_ref() == Some(rv)) {
            let mut seen: Vec<String> = Vec::new();
            for r in &refs {
                let v = r[k].1.clone().unwrap_or_else(|| "\u{2014}".into());
                let v = show(name, &v, &v);
                if !seen.contains(&v) {
                    seen.push(v);
                }
            }
            rows.push(row("varies", show(name, value, value), seen.join(" | ")));
        } else if value == rv {
            rows.push(row(
                "consistent",
                show(name, value, rv),
                show(name, rv, value),
            ));
        } else {
            rows.push(row(
                "inconsistent",
                show(name, value, rv),
                show(name, rv, value),
            ));
        }
    }
    rows
}

pub fn compare(item: &ParsedImage, references: &[ParsedImage]) -> Vec<Signal> {
    let n = compared_with(item, references).len();
    let rows = table(item, references);
    let agree: Vec<String> = rows
        .iter()
        .filter(|r| r.status == "consistent")
        .map(|r| match r.item.as_str() {
            "none" | "absent" => format!("{} (absent in both)", r.property),
            _ => r.property.clone(),
        })
        .collect();
    let varies = rows.iter().filter(|r| r.status == "varies").count();
    let limits = |s: Signal| {
        s.with("varies", varies.to_string())
            .with("set_aside", (references.len() - n).to_string())
    };
    let differ: Vec<String> = rows
        .iter()
        .filter(|r| r.status == "inconsistent")
        .map(|r| {
            format!(
                "{}: item {} vs reference {}",
                r.property, r.item, r.reference
            )
        })
        .collect();
    let mut signals: Vec<Signal> = rows
        .iter()
        .filter(|r| r.status == "other_format")
        .map(|r| {
            Signal::new("REFERENCE_FORMAT_DIFFERS", "info")
                .with("n", n.to_string())
                .with("item", r.item.clone())
                .with("reference", r.reference.clone())
        })
        .collect();
    // One result per item about the reference set: inconsistent when any compared property differs,
    // otherwise consistent; the per-property table (`table`) goes into the report.
    if !differ.is_empty() {
        signals.push(limits(
            Signal::new("REFERENCE_INCONSISTENT", "medium")
                .with("n", n.to_string())
                .with("differences", differ.join("; "))
                .with("agreeing", agree.len().to_string()),
        ));
    } else if !agree.is_empty() {
        signals.push(limits(
            Signal::new("REFERENCE_CONSISTENT", "info")
                .with("n", n.to_string())
                .with("compared", agree.join(", ")),
        ));
    }
    signals
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::qt::ijg_tables;
    use crate::model::{Component, JpegInfo, Metadata, QuantTable, Tag};

    fn img(q: u8, w: u32, h: u32, tags: &[&str], sub: &str) -> ParsedImage {
        let (l, c) = ijg_tables(q);
        ParsedImage {
            format: Format::Jpeg,
            width: w,
            height: h,
            structure: vec![],
            metadata: Metadata {
                tags: tags
                    .iter()
                    .map(|n| Tag {
                        group: "IFD0".into(),
                        id: 0,
                        name: n.to_string(),
                        value: "x".into(),
                    })
                    .collect(),
                makernote_present: true,
                ..Default::default()
            },
            jpeg: Some(JpegInfo {
                components: vec![
                    Component {
                        id: 1,
                        h: 2,
                        v: 2,
                        tq: 0,
                    },
                    Component {
                        id: 2,
                        h: 1,
                        v: 1,
                        tq: 1,
                    },
                ],
                qtables: vec![
                    QuantTable {
                        id: 0,
                        precision: 0,
                        values: l.to_vec(),
                    },
                    QuantTable {
                        id: 1,
                        precision: 0,
                        values: c.to_vec(),
                    },
                ],
                markers: vec![
                    "SOI".into(),
                    "APP1/Exif".into(),
                    "DQT".into(),
                    "SOF0".into(),
                    "EOI".into(),
                ],
                subsampling: sub.into(),
                ..Default::default()
            }),
            png: None,
            webp: None,
            heif: None,
            thumbnail: None,
            signals: vec![],
        }
    }

    #[test]
    fn consistent_and_inconsistent() {
        let refs = [
            img(92, 4000, 3000, &["Make", "Model"], "4:2:0"),
            img(92, 3000, 4000, &["Make", "Model"], "4:2:0"),
        ];
        let same = img(92, 4000, 3000, &["Make", "Model"], "4:2:0");
        let s = compare(&same, &refs);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].code, "REFERENCE_CONSISTENT");
        assert!(s[0].params["compared"].contains("quantization tables"));
        assert!(s[0].params["compared"].contains("resolution"));
        let edited = img(85, 4000, 3000, &["Make", "Model", "Software"], "4:4:4");
        let s = compare(&edited, &refs);
        assert_eq!(s[0].code, "REFERENCE_INCONSISTENT");
        let d = &s[0].params["differences"];
        assert!(d.contains("quantization tables: item"), "{d}");
        assert!(
            d.contains("chroma subsampling: item 4:4:4 vs reference 4:2:0"),
            "{d}"
        );
        assert!(
            d.contains("EXIF tag set: item 3 items incl. IFD0:Software"),
            "{d}"
        );
        assert!(d.contains("EXIF tag count: item 3 vs reference 2"), "{d}");
        assert_eq!(s[0].params["n"], "2");
        assert_eq!(s.len(), 1, "one finding about the reference set");
        assert!(s[0].params["agreeing"].parse::<u32>().unwrap() > 0);
        let t = table(&edited, &refs);
        let mk = t.iter().find(|r| r.property == "MakerNote").unwrap();
        assert_eq!(mk.status, "consistent");
        assert_eq!(mk.per_reference, ["present", "present"]);
    }

    #[test]
    fn another_format_alone_is_information() {
        let refs = [img(92, 4000, 3000, &["Make"], "4:2:0")];
        let mut png = img(92, 4000, 3000, &["Make"], "4:2:0");
        png.format = Format::Png;
        png.jpeg = None;
        png.thumbnail = Some(vec![0; 4]);
        let codes = |p: &ParsedImage| -> Vec<String> {
            compare(p, &refs)
                .iter()
                .map(|s| s.code.to_string())
                .collect()
        };
        assert_eq!(
            codes(&png),
            ["REFERENCE_FORMAT_DIFFERS", "REFERENCE_CONSISTENT"]
        );
        let s = compare(&png, &refs);
        assert_eq!(s[0].severity.to_string(), "info");
        assert_eq!(
            (
                s[0].params["item"].as_str(),
                s[0].params["reference"].as_str()
            ),
            (Format::Png.name(), Format::Jpeg.name())
        );
        for (row, status) in [
            ("format", "other_format"),
            ("quantization tables", "not_applicable"),
            ("thumbnail", "not_applicable"),
            ("resolution", "consistent"),
        ] {
            let t = table(&png, &refs);
            assert_eq!(t.iter().find(|r| r.property == row).unwrap().status, status);
        }
        // References in two formats, neither of them the item's.
        let mut webp = png.clone();
        webp.format = Format::Webp;
        let mixed = [refs[0].clone(), webp];
        let s = compare(&png, &mixed);
        assert_eq!(s[0].code, "REFERENCE_FORMAT_DIFFERS");
        assert_eq!(
            s[0].params["reference"],
            format!("{}, {}", Format::Jpeg.name(), Format::Webp.name())
        );
        // Two EXIF thumbnails still compare.
        let mut with_thumbnail = refs[0].clone();
        with_thumbnail.thumbnail = Some(vec![]);
        let t = table(&png, &[with_thumbnail]);
        let row = t.iter().find(|r| r.property == "thumbnail").unwrap();
        assert_eq!(row.status, "consistent");
        // A property both formats can hold is still compared.
        png.width = 1000;
        assert_eq!(
            codes(&png),
            ["REFERENCE_FORMAT_DIFFERS", "REFERENCE_INCONSISTENT"]
        );
        let d = &compare(&png, &refs)[1].params["differences"];
        assert!(
            d.contains("resolution") && !d.contains("format:") && !d.contains("thumbnail"),
            "{d}"
        );
    }

    #[test]
    fn a_reference_in_another_format_hides_nothing_in_any_order() {
        let jpeg = img(92, 4000, 3000, &["Make"], "4:2:0");
        let mut png = img(92, 1080, 2400, &[], "4:2:0");
        png.format = Format::Png;
        png.jpeg = None;
        let item = img(70, 4000, 3000, &[], "4:4:4");
        let alone = compare(&item, std::slice::from_ref(&jpeg));
        for refs in [[jpeg.clone(), png.clone()], [png.clone(), jpeg.clone()]] {
            let s = compare(&item, &refs);
            assert_eq!(s.len(), 1);
            assert_eq!(s[0].code, "REFERENCE_INCONSISTENT");
            assert_eq!(s[0].params["differences"], alone[0].params["differences"]);
            assert_eq!(
                (s[0].params["n"].as_str(), s[0].params["set_aside"].as_str()),
                ("1", "1")
            );
            // The table still shows every reference.
            assert_eq!(table(&item, &refs)[0].per_reference.len(), 2);
        }
    }

    #[test]
    fn a_damaged_or_empty_image_is_no_reference() {
        let mut p = img(92, 4000, 3000, &[], "4:2:0");
        assert_eq!(unusable(&p), None);
        let cut = "JPEG structure: the file ends without an EOI marker";
        p.metadata.problems.push(cut.into());
        assert_eq!(unusable(&p).as_deref(), Some(cut));
        p.metadata.problems = vec!["EXIF: an unreadable tag".into()];
        assert_eq!(unusable(&p), None);
        p.signals = vec![
            Signal::new("HEIF_STRUCTURE_ANOMALY", "low")
                .with("problems", "the primary item is marked hidden"),
        ];
        assert_eq!(unusable(&p), None, "an oddity of a complete file");
        p.signals = vec![Signal::new("HEIF_STRUCTURE_ANOMALY", "low").with(
            "problems",
            "an extent of item 1 (9 bytes at offset 9) lies beyond the end of the file",
        )];
        assert!(unusable(&p).is_some());
        p.signals.clear();
        p.metadata.problems = vec!["EXIF (APP1) could not be read: bad TIFF header".into()];
        assert!(
            unusable(&p).is_some(),
            "no EXIF is not the same as unreadable EXIF"
        );
        p.metadata.problems =
            vec!["HEIF: the Exif item 3 is too short or its offset is invalid".into()];
        assert!(unusable(&p).is_some(), "the same in a HEIF file");
        p.metadata.problems.clear();
        p.signals = vec![
            Signal::new("HEIF_STRUCTURE_ANOMALY", "low")
                .with("problems", "iloc version 7 is not supported"),
        ];
        assert!(unusable(&p).is_some(), "nothing in the file was located");
        p.metadata.problems.clear();
        p.signals.clear();
        p.width = 0;
        assert!(unusable(&p).is_some());
    }

    /// `unusable` reads the texts of the parsers: rewording one there must fail here.
    #[test]
    fn the_damage_texts_are_those_of_the_parsers() {
        let heif = include_str!("../parse/heif.rs");
        let meta = include_str!("../parse/meta.rs");
        for text in HEIF_COMPLETE {
            assert!(heif.contains(&format!("\"{text}")), "{text}");
        }
        let tiles = "grid tiles differ in size (first tile 512×512; item 4 is 256×512)";
        assert!(heif.contains("(first tile {tw}×{th}; {})"));
        assert!(heif_is_complete(tiles));
        assert!(heif_is_complete(&format!(
            "{tiles}; item extents overlap (items 2, 3)"
        )));
        for missing in [
            "too many boxes",
            "the first box is not ftyp",
            "the meta box has no hdlr",
            "the grid has 2×2 cells but references 3 tiles",
            "a text that no list knows",
        ] {
            assert!(!heif_is_complete(missing), "{missing}");
            assert!(
                !heif_is_complete(&format!("{tiles}; {missing}")),
                "{missing}"
            );
        }
        assert!(heif.contains("\"HEIF: the Exif item {} is too short"));
        assert!(meta.contains("\"EXIF ({origin}) could not be read: {e}\""));
    }

    #[test]
    fn varying_reference_property_is_not_compared() {
        let refs = [
            img(92, 4000, 3000, &[], "4:2:0"),
            img(90, 4000, 3000, &[], "4:2:0"),
        ];
        let s = compare(&img(70, 4000, 3000, &[], "4:2:0"), &refs);
        assert!(s.iter().all(|s| {
            !s.params
                .get("differences")
                .is_some_and(|d| d.contains("quantization"))
        }));
        assert!(compare(&refs[0], &[]).is_empty());
        let t = table(&img(70, 4000, 3000, &[], "4:2:0"), &refs);
        let q = t
            .iter()
            .find(|r| r.property == "quantization tables")
            .unwrap();
        assert_eq!(q.status, "varies");
        assert!(q.reference.contains(" | "), "{q:?}");
        let png = t
            .iter()
            .find(|r| r.property == "PNG chunk sequence")
            .unwrap();
        assert_eq!(png.status, "not_applicable");
        let sub = t
            .iter()
            .find(|r| r.property == "chroma subsampling")
            .unwrap();
        assert_eq!(
            (sub.status.as_str(), sub.item.as_str()),
            ("consistent", "4:2:0")
        );
        assert!(table(&refs[0], &[]).is_empty());
    }
}
