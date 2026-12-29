mod common;
use std::process::{Command, Output};
use weksa::{CorpusStore, EntityStore, InventoryStore, PacketStore};

fn weksa(dir: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weksa"))
        .current_dir(dir)
        .args([
            "--corpus",
            "./c.cc",
            "--inventory",
            "./i.cc",
            "--entities",
            "./e.cc",
            "--ontology",
            "./o.cc",
            "--speaker-state",
            "./s.cc",
        ])
        .args(args)
        .output()
        .unwrap()
}

/// Admits the cast entities the tests cite.
fn cast_entities(dir: &std::path::Path, slugs: &[&str]) {
    for slug in slugs {
        let id = format!("entity:{slug}");
        let form = format!("en-US={}", slug.to_uppercase());
        let put = weksa(
            dir,
            &[
                "entity",
                "put",
                &id,
                "--form",
                &form,
                "--origin",
                "cast",
                "--persona",
                slug,
                "--fixture",
                "f.yaml",
            ],
        );
        assert!(put.status.success(), "{}", out(&put));
    }
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr)
}

const ADD: [&str; 16] = [
    "corpus",
    "add",
    "--slug",
    "nibu",
    "--text",
    "Mind the hatch.",
    "--speaker",
    "entity:nibu",
    "--group",
    "scene-1",
    "--admitted-on",
    "2026-10-29",
    "--source",
    "cast-authored",
    "--language",
    "en-US",
];

#[test]
fn seed_add_dump_split_withdraw() {
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["nibu"]);
    let seeded = weksa(d.path(), &["inventory", "seed"]);
    assert!(seeded.status.success(), "{}", out(&seeded));
    assert!(out(&seeded).contains("seeded rev:1"));
    let again = weksa(d.path(), &["inventory", "seed"]);
    assert!(
        !again.status.success(),
        "a second seed is refused: {}",
        out(&again)
    );
    let dump = out(&weksa(d.path(), &["inventory", "dump"]));
    assert!(
        dump.contains("rev:1") && dump.contains("speech_act:5") && dump.contains("warn"),
        "{dump}"
    );

    // A cast-authored item needs its persona, fixture and author.
    let missing = weksa(d.path(), &ADD);
    assert!(
        !missing.status.success() && out(&missing).contains("--persona"),
        "{}",
        out(&missing)
    );
    let mut add = ADD.to_vec();
    add.extend([
        "--persona",
        "nibu",
        "--fixture",
        "f.yaml",
        "--author",
        "Ada Writer",
    ]);
    let added = weksa(d.path(), &add);
    assert!(
        added.status.success() && out(&added).contains("Added item:nibu:1"),
        "{}",
        out(&added)
    );
    // The same text under a new key is refused (S6); another text is not.
    let copy = weksa(d.path(), &add);
    assert!(
        !copy.status.success() && out(&copy).contains("S6TextHeld"),
        "{}",
        out(&copy)
    );
    let mut other = add.clone();
    other[5] = "Mind the other hatch.";
    let second = weksa(d.path(), &other);
    assert!(
        out(&second).contains("Added item:nibu:2"),
        "{}",
        out(&second)
    );

    let dump = out(&weksa(d.path(), &["corpus", "dump"]));
    assert!(
        dump.contains("item:nibu:1")
            && dump.contains("Mind the hatch.")
            && dump.contains("CastAuthored"),
        "{dump}"
    );
    let split = out(&weksa(d.path(), &["split", "item:nibu:1"]));
    assert!(
        ["Train", "Validation", "Test"]
            .iter()
            .any(|s| split.trim() == *s),
        "{split}"
    );
    assert!(!weksa(d.path(), &["split", "item:nibu:9"]).status.success());

    let withdrawn = weksa(d.path(), &["corpus", "withdraw", "item:nibu:1"]);
    assert!(withdrawn.status.success());
    assert!(out(&weksa(d.path(), &["corpus", "dump"])).contains("withdrawn"));
}

#[test]
fn model_written_and_public_domain_sources_name_their_provenance() {
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["s", "player"]);
    let base = [
        "corpus",
        "add",
        "--language",
        "en-US",
        "--slug",
        "x",
        "--speaker",
        "entity:s",
        "--group",
        "g",
        "--admitted-on",
        "2026-10-29",
    ];
    // S6 refuses one text under two keys, so each run writes its own.
    let runs = std::cell::Cell::new(0);
    let run = |extra: &[&str]| {
        runs.set(runs.get() + 1);
        let text = format!("line {}", runs.get());
        let mut args = base.to_vec();
        args.extend_from_slice(&["--text", &text]);
        args.extend_from_slice(extra);
        weksa(d.path(), &args)
    };
    let no_family = run(&["--source", "model-written"]);
    assert!(
        !no_family.status.success() && out(&no_family).contains("--model-family"),
        "{}",
        out(&no_family)
    );
    let not_an_enum_value = run(&["--source", "model-written", "--model-family", "m"]);
    assert!(
        !not_an_enum_value.status.success(),
        "{}",
        out(&not_an_enum_value)
    );
    let model = run(&[
        "--source",
        "model-written",
        "--model-family",
        "open-ai",
        "--generator",
        "g",
    ]);
    assert!(model.status.success(), "{}", out(&model));
    let dump = weksa(d.path(), &["corpus", "dump"]);
    assert!(
        out(&dump).contains("OpenAi") && out(&dump).contains("generator: Some(\"g\")"),
        "{}",
        out(&dump)
    );
    let no_work = run(&["--source", "public-domain", "--author", "a"]);
    assert!(
        !no_work.status.success() && out(&no_work).contains("--work"),
        "{}",
        out(&no_work)
    );
    let pd = run(&[
        "--source",
        "public-domain",
        "--work",
        "w",
        "--author",
        "a",
        "--edition-url",
        "https://example.org/w",
        "--licence",
        "Public domain",
        "--jurisdiction",
        "US",
        "--translator",
        "T. Translator",
        "--edition-year",
        "1891",
    ]);
    assert!(pd.status.success(), "{}", out(&pd));
    let bad_turn = run(&[
        "--source",
        "operator-written",
        "--prior-turn",
        "no equals sign",
    ]);
    assert!(
        !bad_turn.status.success() && out(&bad_turn).contains("speaker=text"),
        "{}",
        out(&bad_turn)
    );
    let turn = run(&[
        "--source",
        "operator-written",
        "--prior-turn",
        "entity:player=hello",
    ]);
    assert!(turn.status.success(), "{}", out(&turn));
}

#[test]
fn validate_reports_each_packet() {
    let d = tempfile::tempdir().unwrap();
    let w = common::world();
    let full = w.dir.path().join("i.cc");
    let packets = d.path().join("p.cc");
    let packet = common::good();
    PacketStore::open(&packets)
        .unwrap()
        .admit(packet.clone(), &w.inventory, &w.corpus, &w.entities)
        .unwrap();

    let validate = |inventory: &std::path::Path, extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_weksa"))
            .arg("--inventory")
            .arg(inventory)
            .arg("validate")
            .arg(&packets)
            .args(extra)
            .output()
            .unwrap()
    };
    let ok = validate(&full, &[]);
    assert!(
        ok.status.success() && out(&ok).contains(&format!("ok {}", packet.id)),
        "{}",
        out(&ok)
    );
    assert!(validate(&full, &[packet.id.as_str()]).status.success());
    assert!(!validate(&full, &["packet:missing"]).status.success());
    // Against an inventory that only reaches revision 1 the same packet is refused, by rule.
    let short = d.path().join("short.cc");
    let (rev1, entries1) = weksa::inventory::seed();
    InventoryStore::open(&short)
        .unwrap()
        .admit_revision(rev1, entries1)
        .unwrap();
    let refused = validate(&short, &[]);
    assert!(
        !refused.status.success()
            && out(&refused).contains("V10: the inventory revision has no record"),
        "{}",
        out(&refused)
    );
    assert!(
        !out(&refused).contains("V10UnknownRevision"),
        "{}",
        out(&refused)
    );
}

#[test]
fn schema_writes_the_published_files() {
    let d = tempfile::tempdir().unwrap();
    let o = weksa(d.path(), &["schema", "--out", "s"]);
    assert!(o.status.success(), "{}", out(&o));
    let mut names: Vec<String> = std::fs::read_dir(d.path().join("s"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "weksa.corpus_item.schema.json",
            "weksa.entity.schema.json",
            "weksa.interlingua_packet.schema.json",
            "weksa.inventory_entry.schema.json",
            "weksa.inventory_revision.schema.json",
            "weksa.loop_decision.schema.json",
            "weksa.loop_round.schema.json",
            "weksa.loop_run.schema.json",
            "weksa.ontology_entry.schema.json",
            "weksa.scene.schema.json",
            "weksa.speaker.schema.json"
        ]
    );
}

#[test]
fn entity_put_and_name_spans() {
    let d = tempfile::tempdir().unwrap();
    let put = |args: &[&str]| {
        let mut all = vec![
            "entity",
            "put",
            "entity:kay",
            "--origin",
            "cast",
            "--fixture",
            "f.yaml",
        ];
        all.extend_from_slice(args);
        weksa(d.path(), &all)
    };
    let no_persona = put(&["--form", "en-US=Kay"]);
    assert!(
        !no_persona.status.success() && out(&no_persona).contains("--persona"),
        "{}",
        out(&no_persona)
    );
    let first = put(&["--form", "en-US=Kay", "--persona", "kay"]);
    assert!(
        first.status.success() && out(&first).contains("Added entity:kay"),
        "{}",
        out(&first)
    );
    // Forms append; a language's forms keep the order given.
    let grown = put(&[
        "--form",
        "en-US=Kay",
        "--form",
        "en-US=Kay's",
        "--persona",
        "kay",
    ]);
    assert!(grown.status.success(), "{}", out(&grown));
    let shrunk = put(&["--form", "en-US=Kay", "--persona", "kay"]);
    assert!(
        !shrunk.status.success() && out(&shrunk).contains("EntityNotAppendOnly"),
        "{}",
        out(&shrunk)
    );
    let dump = out(&weksa(d.path(), &["entity", "dump"]));
    assert!(
        dump.contains("entity:kay") && dump.contains("Kay's"),
        "{dump}"
    );

    cast_entities(d.path(), &["nibu"]);
    let add = |range: &str, text: &str| {
        weksa(
            d.path(),
            &[
                "corpus",
                "add",
                "--language",
                "en-US",
                "--slug",
                "kay",
                "--text",
                text,
                "--speaker",
                "entity:nibu",
                "--group",
                "g",
                "--admitted-on",
                "2026-10-29",
                "--source",
                "operator-written",
                "--name",
                range,
            ],
        )
    };
    let named = add("0..3=entity:kay", "Kay left.");
    assert!(named.status.success(), "{}", out(&named));
    let unequal = add("0..3=entity:kay", "Kai left.");
    assert!(
        !unequal.status.success() && out(&unequal).contains("NameSpanNotAForm"),
        "{}",
        out(&unequal)
    );
    let malformed = add("0-3", "Kay again.");
    assert!(
        !malformed.status.success() && out(&malformed).contains("start..end=entity"),
        "{}",
        out(&malformed)
    );
    let dump = out(&weksa(d.path(), &["corpus", "dump"]));
    assert!(
        dump.contains("names:") && dump.contains("entity:kay"),
        "{dump}"
    );
}

#[test]
fn entity_origin_flags_must_match_origin() {
    let d = tempfile::tempdir().unwrap();
    let put = |args: &[&str]| {
        let mut all = vec!["entity", "put", "entity:kay", "--form", "en-US=Kay"];
        all.extend_from_slice(args);
        weksa(d.path(), &all)
    };
    for mismatched in [
        &["--origin", "live"][..],
        &["--origin", "live", "--persona", "kay", "--work", "edda"],
        &[
            "--origin",
            "live",
            "--persona",
            "kay",
            "--fixture",
            "f.yaml",
        ],
        &["--origin", "cast", "--persona", "kay"],
        &["--origin", "cast", "--fixture", "f.yaml"],
        &[
            "--origin",
            "cast",
            "--persona",
            "kay",
            "--fixture",
            "f.yaml",
            "--work",
            "edda",
        ],
        &["--origin", "public-domain"],
        &[
            "--origin",
            "public-domain",
            "--work",
            "edda",
            "--persona",
            "kay",
        ],
        &[
            "--origin",
            "public-domain",
            "--work",
            "edda",
            "--fixture",
            "f.yaml",
        ],
        &["--origin", "cast", "--persona", "", "--fixture", "f.yaml"],
        &["--origin", "cast", "--persona", "kay", "--fixture", ""],
        &["--origin", "live", "--persona", ""],
        &["--origin", "public-domain", "--work", ""],
    ] {
        let o = put(mismatched);
        assert!(!o.status.success(), "{mismatched:?}: {}", out(&o));
    }
    assert!(!out(&weksa(d.path(), &["entity", "dump"])).contains("entity:kay"));
    assert!(
        put(&["--origin", "live", "--persona", "kay"])
            .status
            .success()
    );
    let work = weksa(
        d.path(),
        &[
            "entity",
            "put",
            "entity:brokkr",
            "--form",
            "en-US=Brokkr",
            "--origin",
            "public-domain",
            "--work",
            "edda",
        ],
    );
    assert!(work.status.success(), "{}", out(&work));
    assert!(out(&weksa(d.path(), &["entity", "dump"])).contains("PublicDomain"));
}

#[test]
fn intake_normalizes_to_nfc() {
    let d = tempfile::tempdir().unwrap();
    // A decomposed form and decomposed text meet as the same composed bytes.
    let put = weksa(
        d.path(),
        &[
            "entity",
            "put",
            "entity:rene",
            "--form",
            "fr=Rene\u{301}",
            "--origin",
            "live",
            "--persona",
            "rene",
        ],
    );
    assert!(put.status.success(), "{}", out(&put));
    cast_entities(d.path(), &["nibu"]);
    let add = weksa(
        d.path(),
        &[
            "corpus",
            "add",
            "--slug",
            "rene",
            "--text",
            "Rene\u{301} part.",
            "--language",
            "fr",
            "--speaker",
            "entity:nibu",
            "--group",
            "g",
            "--admitted-on",
            "2026-10-29",
            "--source",
            "operator-written",
            "--name",
            "0..5=entity:rene",
        ],
    );
    assert!(add.status.success(), "{}", out(&add));
    let dump = out(&weksa(d.path(), &["corpus", "dump"]));
    assert!(dump.contains("Ren\u{e9} part."), "{dump}");
}

/// `corpus add` of "Mind the hatch." by `entity:nibu` under `source`, with
/// `extra` flags.
fn add_with(dir: &std::path::Path, source: &str, extra: &[&str]) -> Output {
    let mut args = vec![
        "corpus",
        "add",
        "--language",
        "en-US",
        "--slug",
        "nibu",
        "--text",
        "Mind the hatch.",
        "--speaker",
        "entity:nibu",
        "--group",
        "scene-1",
        "--admitted-on",
        "2026-10-29",
        "--source",
        source,
    ];
    args.extend_from_slice(extra);
    weksa(dir, &args)
}

#[test]
fn source_flags_must_match_the_source() {
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["nibu"]);
    // A provenance flag that does not apply to --source refuses, naming the flag.
    for (source, extra, flag) in [
        ("operator-written", &["--persona", "p"][..], "--persona"),
        (
            "operator-approved",
            &["--note", "n", "--work", "w"],
            "--work",
        ),
        (
            "public-domain",
            &[
                "--work",
                "w",
                "--author",
                "a",
                "--edition-url",
                "u",
                "--licence",
                "l",
                "--jurisdiction",
                "j",
                "--translator",
                "t",
                "--edition-year",
                "1891",
                "--note",
                "n",
            ],
            "--note",
        ),
        (
            "cast-authored",
            &[
                "--persona",
                "p",
                "--fixture",
                "f",
                "--author",
                "a",
                "--generator",
                "g",
            ],
            "--generator",
        ),
        (
            "model-written",
            &["--model-family", "unrecorded", "--edition-url", "u"],
            "--edition-url",
        ),
        (
            "operator-written",
            &["--model-family", "unrecorded"],
            "--model-family",
        ),
        (
            "model-written",
            &[
                "--model-family",
                "unrecorded",
                "--prompt-digest",
                "d",
                "--fixture",
                "f",
            ],
            "--fixture",
        ),
        // A source missing a flag it needs.
        (
            "cast-authored",
            &["--persona", "p", "--fixture", "f"],
            "--author",
        ),
        (
            "public-domain",
            &["--work", "w", "--edition-url", "u"],
            "--author",
        ),
        (
            "public-domain",
            &[
                "--work",
                "w",
                "--author",
                "a",
                "--edition-url",
                "u",
                "--jurisdiction",
                "j",
                "--translator",
                "t",
                "--edition-year",
                "1891",
            ],
            "--licence",
        ),
        (
            "public-domain",
            &[
                "--work",
                "w",
                "--author",
                "a",
                "--edition-url",
                "u",
                "--licence",
                "l",
                "--translator",
                "t",
                "--edition-year",
                "1891",
            ],
            "--jurisdiction",
        ),
        (
            "public-domain",
            &[
                "--work",
                "w",
                "--author",
                "a",
                "--edition-url",
                "u",
                "--licence",
                "l",
                "--jurisdiction",
                "j",
                "--edition-year",
                "1891",
            ],
            "--translator",
        ),
        (
            "public-domain",
            &[
                "--work",
                "w",
                "--author",
                "a",
                "--edition-url",
                "u",
                "--licence",
                "l",
                "--jurisdiction",
                "j",
                "--translator",
                "t",
            ],
            "--edition-year",
        ),
        // Empty provenance strings.
        (
            "model-written",
            &["--model-family", "unrecorded", "--generator", ""],
            "",
        ),
        (
            "model-written",
            &["--model-family", "unrecorded", "--prompt-digest", ""],
            "",
        ),
        (
            "cast-authored",
            &["--persona", "", "--fixture", "f", "--author", "a"],
            "",
        ),
        ("operator-approved", &["--note", ""], ""),
    ] {
        let o = add_with(d.path(), source, extra);
        assert!(!o.status.success(), "{source} {extra:?}: {}", out(&o));
        assert!(out(&o).contains(flag), "{source} {extra:?}: {}", out(&o));
    }
    assert!(!out(&weksa(d.path(), &["corpus", "dump"])).contains("item:"));
    // A source whose flags all apply is admitted; --author reaches a
    // cast-authored item.
    let cast = add_with(
        d.path(),
        "cast-authored",
        &["--persona", "p", "--fixture", "f", "--author", "Ada Writer"],
    );
    assert!(cast.status.success(), "{}", out(&cast));
    let dump = out(&weksa(d.path(), &["corpus", "dump"]));
    assert!(dump.contains("author: \"Ada Writer\""), "{dump}");
}

#[test]
fn malformed_intake_never_echoes_its_values() {
    const CANARY: &str = "CANARY-7f3a";
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["nibu"]);
    let shape = |value: &str| format!("{CANARY}{value}");
    let puts = [
        (vec![shape("")], "--form"),
        (vec![shape("_x=Kay")], ""),
        (vec![format!("en-US={CANARY}\u{7}")], ""),
        (vec![format!("{CANARY}_x=Kay")], ""),
    ];
    for (forms, flag) in puts {
        let mut args = vec![
            "entity",
            "put",
            "entity:kay",
            "--origin",
            "live",
            "--persona",
            "kay",
        ];
        for f in &forms {
            args.extend(["--form", f]);
        }
        let o = weksa(d.path(), &args);
        assert!(!o.status.success(), "{forms:?}: {}", out(&o));
        assert!(!out(&o).contains(CANARY), "{forms:?}: {}", out(&o));
        assert!(out(&o).contains(flag), "{forms:?}: {}", out(&o));
    }
    let bad_turn = [shape(""), format!("{CANARY}=hello")];
    let bad_name = [
        shape(""),
        format!("0..1={CANARY}"),
        format!("{CANARY}..1=entity:nibu"),
        format!("0..{CANARY}=entity:nibu"),
    ];
    let cases = bad_turn
        .iter()
        .map(|t| ("--prior-turn", t))
        .chain(bad_name.iter().map(|n| ("--name", n)));
    for (flag, value) in cases {
        let o = add_with(d.path(), "operator-written", &[flag, value]);
        assert!(!o.status.success(), "{flag} {value}: {}", out(&o));
        assert!(!out(&o).contains(CANARY), "{flag} {value}: {}", out(&o));
        assert!(out(&o).contains(flag), "{flag} {value}: {}", out(&o));
    }
}

#[test]
fn every_decomposed_form_and_turn_is_stored_composed() {
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["nibu"]);
    let put = weksa(
        d.path(),
        &[
            "entity",
            "put",
            "entity:rene",
            "--form",
            "fr=Rene\u{301}",
            "--form",
            "fr=Zoe\u{308}",
            "--origin",
            "live",
            "--persona",
            "rene",
        ],
    );
    assert!(put.status.success(), "{}", out(&put));
    let rene = EntityStore::open(&d.path().join("e.cc"))
        .unwrap()
        .get(&"entity:rene".parse().unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(rene.forms[0].forms, ["Ren\u{e9}", "Zo\u{eb}"]);
    let add = add_with(
        d.path(),
        "operator-written",
        &["--prior-turn", "entity:rene=Cafe\u{301} now"],
    );
    assert!(add.status.success(), "{}", out(&add));
    let item = CorpusStore::open(&d.path().join("c.cc"))
        .unwrap()
        .get("item:nibu:1")
        .unwrap()
        .unwrap();
    assert_eq!(item.prior_turns[0].text, "Caf\u{e9} now");
}

/// An Ollama stand-in: every text embeds to `[1, its length]`, so identical
/// texts have cosine 1.
fn fake_embedder() -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = vec![0u8; 65536];
            let mut n = 0;
            let body = loop {
                n += stream.read(&mut buf[n..]).unwrap();
                let text = String::from_utf8_lossy(&buf[..n]).into_owned();
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let want: usize = head
                        .to_lowercase()
                        .split("content-length: ")
                        .nth(1)
                        .unwrap()
                        .split("\r\n")
                        .next()
                        .unwrap()
                        .parse()
                        .unwrap();
                    if body.len() >= want {
                        break body.to_string();
                    }
                }
            };
            let body: serde_json::Value = serde_json::from_str(&body).unwrap();
            let vectors: Vec<Vec<f64>> = body["input"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| vec![1.0, t.as_str().unwrap().len() as f64])
                .collect();
            let reply = serde_json::json!({ "embeddings": vectors }).to_string();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{reply}",
                reply.len()
            )
            .unwrap();
        }
    });
    url
}

#[test]
fn proof_packet_pronounces_and_the_item_scores_against_its_own_text() {
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["nibu"]);
    for args in [&["inventory", "seed"][..], &["inventory", "proof"]] {
        let run = weksa(d.path(), args);
        assert!(run.status.success(), "{}", out(&run));
    }
    let item = weksa(
        d.path(),
        &[
            "corpus",
            "add",
            "--language",
            "en-US",
            "--slug",
            "nibu",
            "--text",
            "Warning: you may endanger yourself by touching the control. NIBU will stop that.",
            "--speaker",
            "entity:nibu",
            "--group",
            "scene-1",
            "--admitted-on",
            "2026-11-01",
            "--source",
            "operator-written",
        ],
    );
    assert!(item.status.success(), "{}", out(&item));
    let admitted = weksa(d.path(), &["packet", "proof", "./p.cc"]);
    assert!(
        admitted.status.success() && out(&admitted).contains("admitted packet:6e6962752d303031"),
        "{}",
        out(&admitted)
    );
    let missing = weksa(d.path(), &["pronounce", "./p.cc", "packet:0000000000000000"]);
    assert!(!missing.status.success() && out(&missing).contains("no such packet"));

    // IPA is the ruled pronunciation or nothing: spelling is not one.
    let args = ["pronounce", "./p.cc", "packet:6e6962752d303031"];
    let unruled = weksa(d.path(), &args);
    assert!(
        !unruled.status.success() && out(&unruled).contains("entity has no ruled pronunciation"),
        "{}",
        out(&unruled)
    );
    for leak in ["NoPronunciation", "entity:nibu", "entity {"] {
        assert!(!out(&unruled).contains(leak), "{leak}: {}", out(&unruled));
    }
    let ruled = weksa(
        d.path(),
        &[
            "entity",
            "put",
            "entity:nibu",
            "--form",
            "en-US=NIBU",
            "--origin",
            "cast",
            "--persona",
            "nibu",
            "--fixture",
            "f.yaml",
            "--pronunciation",
            "en-US=ˈnibu",
            "--ruled-by",
            "Nibu",
            "--ruled-on",
            "2026-11-07",
            "--ruling-source",
            "test",
            "--rejected",
            "ˈnɪbu",
        ],
    );
    assert!(ruled.status.success(), "{}", out(&ruled));
    let ipa = weksa(d.path(), &args);
    assert!(ipa.status.success(), "{}", out(&ipa));
    assert_eq!(String::from_utf8(ipa.stdout).unwrap(), "ˈnibu\n");
    // The phones line is the committed fixture, byte for byte.
    let phones = weksa(
        d.path(),
        &["pronounce", "./p.cc", "packet:6e6962752d303031", "--phones"],
    );
    assert!(phones.status.success(), "{}", out(&phones));
    let fixture = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/phonology/fixtures/nibu-en-US.phones.json"),
    )
    .unwrap();
    assert_eq!(String::from_utf8(phones.stdout).unwrap(), fixture);
    // The old lowering subcommand is gone: clap's usage error, exit 2.
    let gone = weksa(d.path(), &["lower", "./p.cc", "packet:6e6962752d303031"]);
    assert_eq!(gone.status.code(), Some(2), "{}", out(&gone));

    // The item's own text, as the scorer's output.
    let text = "Warning: you may endanger yourself by touching the control. NIBU will stop that.";
    std::fs::write(d.path().join("out.txt"), text).unwrap();
    let url = fake_embedder();
    let scored = weksa(
        d.path(),
        &[
            "score",
            "item:nibu:1",
            "--output",
            "out.txt",
            "--ollama-url",
            &url,
        ],
    );
    assert!(scored.status.success(), "{}", out(&scored));
    assert_eq!(
        out(&scored).trim(),
        "item:nibu:1 chrf=100.00 meaning=1.0000"
    );
    let unknown = weksa(
        d.path(),
        &[
            "score",
            "item:nibu:9",
            "--output",
            "out.txt",
            "--ollama-url",
            &url,
        ],
    );
    assert!(!unknown.status.success() && out(&unknown).contains("no such item"));
    assert!(!out(&unknown).contains("item:nibu:9"), "{}", out(&unknown));
}

/// Runs `args` and demands a refusal whose text holds `reason` and none of the
/// identifiers the caller supplied.
fn refuses_without_echo(d: &std::path::Path, args: &[&str], reason: &str) {
    let o = weksa(d, args);
    let text = out(&o);
    assert!(!o.status.success(), "{args:?}: {text}");
    assert!(text.contains(reason), "{args:?} lacks {reason:?}: {text}");
    for a in args.iter().filter(|a| a.to_lowercase().contains("canary")) {
        // An argument may carry the canary beside flag syntax (`--x=...`); the
        // identifier itself is the part from the canary on.
        let id = &a[a.to_lowercase().find("canary").unwrap()..];
        assert!(
            !text.to_lowercase().contains(&id.to_lowercase()),
            "{args:?} echoes {id:?}: {text}"
        );
    }
}

#[test]
fn cli_errors_never_echo_identifiers() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    cast_entities(p, &["nibu"]);
    let add = |extra: &[&str]| -> Vec<String> {
        ["corpus", "add", "--language", "en-US", "--admitted-on", "2026-10-29"]
            .into_iter()
            .chain(extra.iter().copied())
            .map(String::from)
            .collect()
    };
    let run = |args: Vec<String>, reason: &str| {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        refuses_without_echo(p, &refs, reason);
    };
    // The positional entity id, malformed and well formed but unheld.
    refuses_without_echo(
        p,
        &[
            "entity",
            "put",
            "canary-id",
            "--form",
            "en-US=X",
            "--origin",
            "live",
            "--persona",
            "k",
        ],
        "not a EntityId",
    );
    // --speaker: a malformed id, and a well formed one no entity holds.
    run(
        add(&[
            "--slug",
            "q",
            "--text",
            "Hello there.",
            "--speaker",
            "canary-speaker",
            "--group",
            "g",
            "--source",
            "operator-written",
        ]),
        "--speaker",
    );
    run(
        add(&[
            "--slug",
            "q",
            "--text",
            "Hello there.",
            "--speaker",
            "entity:canary",
            "--group",
            "g",
            "--source",
            "operator-written",
        ]),
        "UnknownEntity",
    );
    // clap enum values.
    run(
        add(&[
            "--slug",
            "q",
            "--text",
            "Hello there.",
            "--speaker",
            "entity:nibu",
            "--group",
            "g",
            "--source",
            "canary-source",
        ]),
        "--source",
    );
    refuses_without_echo(
        p,
        &[
            "entity",
            "put",
            "entity:kay",
            "--form",
            "en-US=X",
            "--origin",
            "canary-origin",
        ],
        "--origin",
    );
    run(
        add(&[
            "--slug",
            "q",
            "--text",
            "Hello there.",
            "--speaker",
            "entity:nibu",
            "--group",
            "g",
            "--source",
            "model-written",
            "--model-family",
            "canary-family",
        ]),
        "--model-family",
    );
    // Keys on withdraw, split, validate, pronounce and score.
    refuses_without_echo(p, &["corpus", "withdraw", "item:canary:7"], "no such item");
    refuses_without_echo(p, &["split", "item:canary:7"], "no such item");
    std::fs::write(p.join("out.txt"), "text").unwrap();
    refuses_without_echo(
        p,
        &["score", "item:canary:7", "--output", "out.txt"],
        "no such item",
    );
    let packets = weksa(p, &["inventory", "seed"]);
    assert!(packets.status.success(), "{}", out(&packets));
    let made = weksa(p, &["packet", "proof", "p.cc"]);
    let _ = made;
    refuses_without_echo(
        p,
        &["validate", "p.cc", "packet:canary:7"],
        "no such packet",
    );
    refuses_without_echo(p, &["pronounce", "p.cc", "packet:canary:7"], "no such packet");
    // S6 names no held key; S5 names no group.
    let held = weksa(
        p,
        &add(&[
            "--slug",
            "canarya",
            "--text",
            "Fresh words here.",
            "--speaker",
            "entity:nibu",
            "--group",
            "canary-first",
            "--source",
            "operator-written",
        ])
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>(),
    );
    assert!(held.status.success(), "{}", out(&held));
    let copy = add(&[
        "--slug",
        "other",
        "--text",
        "Fresh words here.",
        "--speaker",
        "entity:nibu",
        "--group",
        "g",
        "--source",
        "operator-written",
    ]);
    let copy = weksa(p, &copy.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(
        !copy.status.success() && out(&copy).contains("S6TextHeld"),
        "{}",
        out(&copy)
    );
    assert!(!out(&copy).contains("canary"), "{}", out(&copy));
    let moved = add(&[
        "--slug",
        "other",
        "--text",
        "Corrected words here.",
        "--speaker",
        "entity:nibu",
        "--group",
        "canary-second",
        "--supersedes",
        "item:canarya:1",
        "--source",
        "operator-written",
    ]);
    let moved = weksa(p, &moved.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(
        !moved.status.success() && out(&moved).contains("S5SupersedeGroup"),
        "{}",
        out(&moved)
    );
    assert!(!out(&moved).contains("canary"), "{}", out(&moved));
}

#[test]
fn admitted_on_must_be_a_real_calendar_date() {
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["nibu"]);
    for bad in ["2026-02-30", "", "junk", "2026-13-01", "2026-1-1"] {
        let mut args = ADD.to_vec();
        let at = args.iter().position(|a| *a == "--admitted-on").unwrap();
        args[at + 1] = bad;
        let o = weksa(d.path(), &args);
        assert!(!o.status.success(), "{bad:?}: {}", out(&o));
        assert!(out(&o).contains("--admitted-on"), "{bad:?}: {}", out(&o));
    }
    assert!(!out(&weksa(d.path(), &["corpus", "dump"])).contains("item:"));
}

#[test]
fn clap_errors_never_echo_the_token() {
    let d = tempfile::tempdir().unwrap();
    for args in [
        &["--sentinelflagzz"][..],
        &["validate", "--sentinelflagzz"],
        &["sentinelsubzz"],
        &["corpus", "sentinelsubzz"],
        &["--inventory"],
    ] {
        let o = weksa(d.path(), args);
        let text = out(&o);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {text}");
        assert!(text.contains("error:"), "{args:?}: {text}");
        assert!(
            !text.to_lowercase().contains("sentinel"),
            "{args:?} echoes the token: {text}"
        );
    }
}

#[test]
fn pronunciation_language_is_never_echoed() {
    let d = tempfile::tempdir().unwrap();
    let o = weksa(
        d.path(),
        &[
            "entity",
            "put",
            "entity:nibu",
            "--form",
            "en-US=NIBU",
            "--origin",
            "cast",
            "--persona",
            "nibu",
            "--fixture",
            "f.yaml",
            "--pronunciation",
            "sentinel-LANG=ˈnibu",
            "--ruled-by",
            "N",
            "--ruled-on",
            "2026-11-07",
            "--ruling-source",
            "t",
        ],
    );
    let text = out(&o);
    assert!(
        !o.status.success() && text.contains("names a language that has no --form"),
        "{text}"
    );
    assert!(!text.to_lowercase().contains("sentinel"), "{text}");
}

/// Copies of the Dao De Jing stores where `weksa()` looks for them.
fn dao_stores(dir: &std::path::Path) {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/daodejing");
    for (from, to) in [
        ("corpus.cc", "c.cc"),
        ("inventory.cc", "i.cc"),
        ("entity.cc", "e.cc"),
    ] {
        std::fs::copy(src.join(from), dir.join(to)).unwrap();
    }
    std::fs::write(dir.join("o.cc"), [0x90]).unwrap();
    std::fs::write(dir.join("s.cc"), [0x90]).unwrap();
}

#[test]
fn loop_open_and_unanswered_round() {
    let d = tempfile::tempdir().unwrap();
    dao_stores(d.path());
    let open = |root: &str| {
        weksa(
            d.path(),
            &[
                "loop",
                "open",
                root,
                "--label",
                "smoke",
                "--answerer",
                "fake-model",
                "--panel",
                "en-US",
                "--lowerer-reach",
                "tool-less-relay",
                "--answerer-family",
                "open-ai",
            ],
        )
    };
    let o = open("canaryroot");
    assert!(o.status.success(), "{}", out(&o));
    assert_eq!(out(&o), "opened run:smoke\n");

    // A second open fails and names neither the root nor a path.
    let again = open("canaryroot");
    assert!(!again.status.success());
    let text = out(&again);
    assert!(text.contains("already holds a run"), "{text}");
    for echoed in ["canaryroot", d.path().to_str().unwrap()] {
        assert!(!text.contains(echoed), "{text}");
    }

    // Round 1 is unanswered: three digests, a count, exit 3, no round recorded.
    let round = || weksa(d.path(), &["loop", "round", "canaryroot"]);
    let first = round();
    assert_eq!(first.status.code(), Some(3), "{}", out(&first));
    let text = out(&first);
    let digests: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("unanswered "))
        .filter(|d| d.len() == 16)
        .collect();
    assert_eq!(digests.len(), 3, "{text}");
    assert!(text.ends_with("unanswered 3 of 3\n"), "{text}");
    assert!(!text.contains("canaryroot"), "{text}");
    for digest in &digests {
        assert!(
            d.path()
                .join(format!("canaryroot/round-1/{digest}.prompt"))
                .is_file()
        );
    }

    // Answers that are not drafts record a round of refusals, with no embed call.
    for digest in &digests {
        std::fs::write(
            d.path().join(format!("canaryroot/round-1/{digest}.answer")),
            "not json",
        )
        .unwrap();
    }
    let second = round();
    assert!(second.status.success(), "{}", out(&second));
    assert_eq!(
        out(&second),
        "round 1 rev 4 en-US train n=1 scored=0 chrf=0.00 meaning=0.0000 refused=1 validation n=2 scored=0 chrf=0.00 meaning=0.0000 refused parse=2 admit=0 lower=0 parse-reasons=syntaxx3 lowering=tool-less-relay\n"
    );

    // The global store flags are not read by loop round: a drifted store is refused.
    let mut entities = EntityStore::open(&d.path().join("e.cc")).unwrap();
    entities.put(common::ent("kay", "en-US", &["Kay"])).unwrap();
    let drifted = round();
    assert!(!drifted.status.success());
    assert!(
        out(&drifted).contains("drift in Entities"),
        "{}",
        out(&drifted)
    );
}

fn open_dao_run(d: &std::path::Path) {
    dao_stores(d);
    let o = weksa(
        d,
        &[
            "loop",
            "open",
            "canaryroot",
            "--label",
            "smoke",
            "--answerer",
            "fake-model",
            "--panel",
            "en-US",
            "--lowerer-reach",
            "tool-less-relay",
        ],
    );
    assert!(o.status.success(), "{}", out(&o));
}

/// `weksa loop mint-ontology`: exit 3 and a prompt file until answered, exit 0
/// and the answer path once it is a draft, a missing language or one outside
/// the panel refused, and nothing of the run written.
#[test]
fn loop_mint_ontology_protocol() {
    let d = tempfile::tempdir().unwrap();
    open_dao_run(d.path());
    let root = d.path().join("canaryroot");
    let held = |name: &str| std::fs::read(root.join(name)).unwrap();
    let (run_cc, onto) = (held("run.cc"), std::fs::read(d.path().join("o.cc")).unwrap());
    let mint = |args: &[&str]| weksa(d.path(), &[&["loop", "mint-ontology", "canaryroot"], args].concat());

    let none = mint(&[]);
    assert_eq!(none.status.code(), Some(2), "{}", out(&none));
    assert!(!root.join("ontology-mint").exists());

    let outside = mint(&["--language", "ja-JP"]);
    assert_eq!(outside.status.code(), Some(1), "{}", out(&outside));
    assert_eq!(out(&outside), "language-not-in-panel\n");
    assert!(!root.join("ontology-mint").exists(), "a refused mint wrote a prompt");

    let first = mint(&["--language", "en-US"]);
    assert_eq!(first.status.code(), Some(3), "{}", out(&first));
    let text = out(&first);
    let digest = text.strip_prefix("unanswered ").unwrap().trim_end();
    assert_eq!(digest.len(), 16, "{text}");
    let dir = root.join("ontology-mint");
    assert!(dir.join(format!("{digest}.prompt")).is_file());

    let answer = dir.join(format!("{digest}.answer"));
    std::fs::write(&answer, r#"{"entries":[{"layer":"Grammar","choice":"a pattern"}]}"#).unwrap();
    let done = mint(&["--language", "en-US"]);
    assert_eq!(done.status.code(), Some(0), "{}", out(&done));
    assert_eq!(out(&done), format!("drafted 1 entries canaryroot/ontology-mint/{digest}.answer\n"));

    std::fs::write(&answer, "not json").unwrap();
    let bad = mint(&["--language", "en-US"]);
    assert_eq!(bad.status.code(), Some(1), "{}", out(&bad));
    assert_eq!(out(&bad), "syntax\n");

    assert_eq!(held("run.cc"), run_cc, "the mint wrote the run record");
    assert_eq!(std::fs::read(d.path().join("o.cc")).unwrap(), onto);
}

/// The family `loop open` pinned at `root`, read from the run record.
fn pinned_family(d: &std::path::Path, root: &str, flag: &[&str]) -> weksa::corpus::ModelFamily {
    let mut args = vec![
        "loop",
        "open",
        root,
        "--label",
        "fam",
        "--answerer",
        "fake-model",
        "--panel",
        "en-US",
        "--lowerer-reach",
        "tool-less-relay",
    ];
    args.extend_from_slice(flag);
    let o = weksa(d, &args);
    assert!(o.status.success(), "{}", out(&o));
    weksa::run::RunStores::open(&d.join(root))
        .unwrap()
        .record()
        .answerer_family
}

#[test]
fn loop_open_pins_answerer_family() {
    use weksa::corpus::ModelFamily;
    let d = tempfile::tempdir().unwrap();
    dao_stores(d.path());
    assert_eq!(
        pinned_family(d.path(), "a", &["--answerer-family", "anthropic"]),
        ModelFamily::Anthropic
    );
    assert_eq!(
        pinned_family(d.path(), "b", &["--answerer-family", "mistral"]),
        ModelFamily::Mistral
    );
    // Omitted, the family stays unrecorded and a round prints no own-family line.
    assert_eq!(pinned_family(d.path(), "c", &[]), ModelFamily::Unrecorded);
}

#[test]
fn loop_cycle_needs_a_floor() {
    let d = tempfile::tempdir().unwrap();
    open_dao_run(d.path());
    let o = weksa(d.path(), &["loop", "cycle", "canaryroot"]);
    assert!(!o.status.success());
    let text = out(&o);
    assert!(
        text.contains("the run has no noise floor: record four rounds under the first inventory first"),
        "{text}"
    );
    for echoed in ["canaryroot", d.path().to_str().unwrap()] {
        assert!(!text.contains(echoed), "{text}");
    }
    assert!(!d.path().join("canaryroot/cycle-1").exists());
}

#[test]
fn loop_cycle_asks_then_decides() {
    let d = tempfile::tempdir().unwrap();
    open_dao_run(d.path());
    // Four rounds of refusals: a floor of 0 and a base of 0.
    for n in 1..=4 {
        let first = weksa(d.path(), &["loop", "round", "canaryroot"]);
        assert_eq!(first.status.code(), Some(3), "{}", out(&first));
        for entry in std::fs::read_dir(d.path().join(format!("canaryroot/round-{n}"))).unwrap() {
            let path = entry.unwrap().path();
            std::fs::write(path.with_extension("answer"), "not json").unwrap();
        }
        let second = weksa(d.path(), &["loop", "round", "canaryroot"]);
        assert!(second.status.success(), "{}", out(&second));
    }

    // The editor is asked first: one digest, a count, exit 3, the prompt on disk.
    let ask = weksa(d.path(), &["loop", "cycle", "canaryroot"]);
    assert_eq!(ask.status.code(), Some(3), "{}", out(&ask));
    let text = out(&ask);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    let digest = lines[0].strip_prefix("unanswered ").unwrap();
    assert_eq!(digest.len(), 16, "{text}");
    assert_eq!(lines[1], "unanswered 1 prompts");
    for echoed in ["canaryroot", d.path().to_str().unwrap()] {
        assert!(!text.contains(echoed), "{text}");
    }
    let dir = d.path().join("canaryroot/cycle-1");
    let prompt = std::fs::read_to_string(dir.join(format!("{digest}.prompt"))).unwrap();
    assert!(prompt.starts_with(weksa::context::MINT_INSTRUCTIONS));

    // An answer that is not an edit closes the cycle as a rejection, with no
    // embed call and no echo of the answer.
    std::fs::write(dir.join(format!("{digest}.answer")), "CANARYANSWER").unwrap();
    let done = weksa(d.path(), &["loop", "cycle", "canaryroot"]);
    assert!(done.status.success(), "{}", out(&done));
    assert_eq!(
        out(&done),
        "cycle 1 rev 4->none en-US base=0.0000 candidate=none floor=0.0000 threshold=0.0050 rejected edit-parse lowering=tool-less-relay\n"
    );

    // The next cycle asks afresh in its own directory.
    let next = weksa(d.path(), &["loop", "cycle", "canaryroot"]);
    assert_eq!(next.status.code(), Some(3), "{}", out(&next));
    let text = out(&next);
    assert!(text.ends_with("unanswered 1 prompts\n"), "{text}");
    assert!(!text.to_uppercase().contains("CANARY"), "{text}");
    let asked = text
        .lines()
        .next()
        .unwrap()
        .strip_prefix("unanswered ")
        .unwrap();
    assert_ne!(asked, digest);
    assert!(
        d.path()
            .join(format!("canaryroot/cycle-2/{asked}.prompt"))
            .is_file()
    );
}

#[test]
fn loop_errors_echo_no_input() {
    let d = tempfile::tempdir().unwrap();
    dao_stores(d.path());
    let o = weksa(d.path(), &["loop", "round", "canaryroot"]);
    assert!(!o.status.success());
    assert!(out(&o).contains("holds no run"), "{}", out(&o));
    for args in [
        vec![
            "loop",
            "open",
            "canaryroot",
            "--label",
            "CANARYLABEL",
            "--answerer",
            "m",
            "--panel",
            "en-US",
            "--lowerer-reach",
            "tool-less-relay",
        ],
        vec![
            "loop",
            "open",
            "canaryroot",
            "--label",
            "ok",
            "--answerer",
            "CANARY\n",
            "--panel",
            "en-US",
            "--lowerer-reach",
            "tool-less-relay",
        ],
    ] {
        let o = weksa(d.path(), &args);
        assert!(!o.status.success());
        assert!(!out(&o).to_uppercase().contains("CANARY"), "{}", out(&o));
    }
    // A store path that does not exist.
    let o = Command::new(env!("CARGO_BIN_EXE_weksa"))
        .current_dir(d.path())
        .args([
            "--corpus",
            "./canarystore.cc",
            "loop",
            "open",
            "canaryroot",
            "--label",
            "ok",
            "--answerer",
            "m",
            "--panel",
            "en-US",
            "--lowerer-reach",
            "tool-less-relay",
        ])
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(!out(&o).to_uppercase().contains("CANARY"), "{}", out(&o));
}

#[test]
fn loop_open_requires_the_lowerer_reach_and_pins_it() {
    let d = tempfile::tempdir().unwrap();
    dao_stores(d.path());
    let base = ["loop", "open", "canaryroot", "--label", "smoke", "--answerer", "m", "--panel", "en-US"];
    // No default: the record says how lowerings are answered, or there is no run.
    let o = weksa(d.path(), &base);
    assert!(!o.status.success());
    assert!(out(&o).contains("--lowerer-reach"), "{}", out(&o));
    // A value outside the two names is refused without being echoed.
    let mut args = base.to_vec();
    args.extend(["--lowerer-reach", "CANARYREACH"]);
    let o = weksa(d.path(), &args);
    assert!(!o.status.success());
    assert!(!out(&o).to_uppercase().contains("CANARY"), "{}", out(&o));
    assert!(!d.path().join("canaryroot/run.cc").exists());
    // Either name opens, and the record keeps it.
    let mut args = base.to_vec();
    args.extend(["--lowerer-reach", "briefed-subagent"]);
    let o = weksa(d.path(), &args);
    assert!(o.status.success(), "{}", out(&o));
    let run = weksa::run::RunStores::open(&d.path().join("canaryroot")).unwrap();
    assert_eq!(
        run.record().lowerer_reach,
        weksa::run::LowererReach::BriefedSubagent
    );
}

/// Answers the Dao encode prompts with the Dao packets and every lowering with
/// one sentence.
struct DaoModel;

impl weksa::model::ModelPort for DaoModel {
    fn model(&self) -> &str {
        "fake-model"
    }
    fn answer(&mut self, prompt: &weksa::context::Prompt) -> Result<String, weksa::model::PortError> {
        if prompt.text().starts_with(weksa::context::LOWER_INSTRUCTIONS) {
            return Ok(r#"{"text":"The highest excellence is like the water."}"#.into());
        }
        let n: usize = prompt.item_keys()[0].rsplit(':').next().unwrap().parse().unwrap();
        Ok(serde_json::to_string(&weksa::PacketDraft::of(&weksa::daodejing::packets()[n - 1])).unwrap())
    }
}

#[test]
fn loop_ablate_waits_then_prints_one_line_per_split() {
    let d = tempfile::tempdir().unwrap();
    open_dao_run(d.path());
    let url = fake_embedder();
    let root = d.path().join("canaryroot");

    // Record round 1 the way `loop round` does, then put its lowering answers
    // where the relay would have.
    let mut run = weksa::run::RunStores::open(&root).unwrap();
    let scorer = weksa::Scorer::new(weksa::OllamaEmbedder::new(&url, &run.record().embedder));
    let weksa::run::RoundOutcome::Recorded(r) = weksa::run::round(&mut run, &mut DaoModel, &scorer).unwrap()
    else {
        panic!("answered")
    };
    for call in &r.calls()[3..] {
        std::fs::write(
            root.join(format!("round-1/{}.answer", call.prompt)),
            r#"{"text":"The highest excellence is like the water."}"#,
        )
        .unwrap();
    }

    let ablate = || weksa(d.path(), &["loop", "ablate", "canaryroot", "--round", "1", "--ollama-url", &url]);
    let first = ablate();
    assert_eq!(first.status.code(), Some(3), "{}", out(&first));
    let text = out(&first);
    let digests: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("unanswered "))
        .filter(|d| d.len() == 16)
        .collect();
    // Three replays, three drops and the Validation permutes (2 items).
    assert_eq!(digests.len(), 3 + 3 + 2, "{text}");
    for digest in &digests {
        assert!(root.join(format!("ablation-1/{digest}.prompt")).is_file());
        std::fs::write(
            root.join(format!("ablation-1/{digest}.answer")),
            r#"{"text":"The highest excellence is like the water."}"#,
        )
        .unwrap();
    }
    let second = ablate();
    assert!(second.status.success(), "{}", out(&second));
    let text = out(&second);
    assert_eq!(
        text,
        "en-US train ablation n=1 unusable=0 replay chrf=100.00 meaning=1.000 | drop n=1 chrf=100.00 meaning=1.000 moved=0 ref_gain_chrf=0.00 ref_gain_meaning=0.000 | permute n=0 chrf=none meaning=none moved=0 ref_gain_chrf=none ref_gain_meaning=none\nen-US validation ablation n=2 unusable=0 replay chrf=100.00 meaning=1.000 | drop n=2 chrf=100.00 meaning=1.000 moved=0 ref_gain_chrf=0.00 ref_gain_meaning=0.000 | permute n=2 chrf=100.00 meaning=1.000 moved=0 ref_gain_chrf=0.00 ref_gain_meaning=0.000\n"
    );
    for leaked in ["item:", "packet:", "highest excellence", "canaryroot"] {
        assert!(!text.contains(leaked), "{text}");
    }
}

#[test]
fn cli_loop_relower_exits_3_until_answered_and_refuses_bad_labels() {
    let d = tempfile::tempdir().unwrap();
    open_dao_run(d.path());
    let url = fake_embedder();
    let root = d.path().join("canaryroot");
    let mut run = weksa::run::RunStores::open(&root).unwrap();
    let scorer = weksa::Scorer::new(weksa::OllamaEmbedder::new(&url, &run.record().embedder));
    let weksa::run::RoundOutcome::Recorded(r) = weksa::run::round(&mut run, &mut DaoModel, &scorer).unwrap()
    else {
        panic!("answered")
    };
    let said = r#"{"text":"The highest excellence is like the water."}"#;
    for call in &r.calls()[3..] {
        std::fs::write(root.join(format!("round-1/{}.answer", call.prompt)), said).unwrap();
    }
    let relower = |extra: &[&str]| {
        weksa(
            d.path(),
            &[&["loop", "relower", "canaryroot", "--round", "1", "--lowerer", "tuned-x", "--ollama-url", &url], extra].concat(),
        )
    };

    // Unanswered: exit 3, the digests, a prompt file per digest in the arm's directory.
    let first = relower(&["--arm", "tuned"]);
    assert_eq!(first.status.code(), Some(3), "{}", out(&first));
    let text = out(&first);
    let digests: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("unanswered "))
        .filter(|x| x.len() == 16)
        .collect();
    assert_eq!(digests.len(), 2, "the two Validation prompts: {text}");
    for digest in &digests {
        assert!(root.join(format!("relower-1-tuned/{digest}.prompt")).is_file());
        std::fs::write(root.join(format!("relower-1-tuned/{digest}.answer")), said).unwrap();
    }

    // Answered: one line per language, labelled, naming the lowerer; no verdict without a floor.
    let second = relower(&["--arm", "tuned"]);
    assert!(second.status.success(), "{}", out(&second));
    let text = out(&second);
    assert!(text.starts_with("relower en-US n=2 skipped=0 unusable=0 recorded "), "{text}");
    assert!(text.contains("arm=tuned lowerer=tuned-x"), "{text}");
    assert!(text.contains(" lowering="), "{text}");
    assert!(!text.contains("verdict") && !text.contains("floor"), "{text}");
    for leaked in ["item:", "packet:", "highest excellence", "canaryroot"] {
        assert!(!text.contains(leaked), "{text}");
    }

    // A floor arm that is not answered whole is refused, and never written to.
    let o = relower(&["--arm", "tuned", "--floor", "second"]);
    assert_eq!(o.status.code(), Some(1), "{}", out(&o));
    assert!(!root.join("relower-1-second").exists());

    // Fewer than three floor arms is refused: one pair measures no noise.
    let o = relower(&["--arm", "tuned", "--floor", "second"]);
    assert_eq!(o.status.code(), Some(1), "{}", out(&o));
    assert!(out(&o).contains("three or more floor arms"), "{}", out(&o));

    // Answered floors: a verdict line.
    for label in ["second", "third", "fourth"] {
        std::fs::create_dir_all(root.join(format!("relower-1-{label}"))).unwrap();
        for digest in &digests {
            std::fs::write(root.join(format!("relower-1-{label}/{digest}.answer")), said).unwrap();
        }
    }
    let o = relower(&["--arm", "tuned", "--floor", "second", "--floor", "third", "--floor", "fourth"]);
    assert!(o.status.success(), "{}", out(&o));
    let text = out(&o);
    assert!(text.contains("| floor chrf=0.00") && text.trim_end().ends_with("verdict Rejected(NoGain)"), "{text}");

    // Labels: equal, uppercase, empty, too long, a path.
    let long = "a".repeat(33);
    for args in [
        vec!["--arm", "same", "--floor", "same"],
        vec!["--arm", "Upper"],
        vec!["--arm", ""],
        vec!["--arm", &long],
        vec!["--arm", "../x"],
        vec!["--arm", "tuned", "--floor", "Bad"],
        vec!["--arm", "tuned", "--floor", "b", "--floor", "b", "--floor", "c"],
    ] {
        let o = relower(&args);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {}", out(&o));
    }
}

#[test]
fn cli_loop_calibrate_reads_answered_draws_and_refuses_unanswered_and_bad_labels() {
    let d = tempfile::tempdir().unwrap();
    open_dao_run(d.path());
    let url = fake_embedder();
    let root = d.path().join("canaryroot");
    let mut run = weksa::run::RunStores::open(&root).unwrap();
    let scorer = weksa::Scorer::new(weksa::OllamaEmbedder::new(&url, &run.record().embedder));
    let weksa::run::RoundOutcome::Recorded(r) = weksa::run::round(&mut run, &mut DaoModel, &scorer).unwrap()
    else {
        panic!("answered")
    };
    let said = r#"{"text":"The highest excellence is like the water."}"#;
    for call in &r.calls()[3..] {
        std::fs::write(root.join(format!("round-1/{}.answer", call.prompt)), said).unwrap();
    }
    let calibrate = |extra: &[&str]| {
        weksa(
            d.path(),
            &[&["loop", "calibrate", "canaryroot", "--round", "1", "--ollama-url", &url], extra].concat(),
        )
    };
    let four = ["--prompted", "p1", "--prompted", "p2", "--prompted", "p3", "--prompted", "p4"];

    // Unanswered draws: exit 1, each label with its missing count, no relower directory created.
    let o = calibrate(&four);
    assert_eq!(o.status.code(), Some(1), "{}", out(&o));
    let text = out(&o);
    for label in ["p1", "p2", "p3", "p4"] {
        assert!(text.contains(&format!("unanswered {label} 2")), "{text}");
        assert!(!root.join(format!("relower-1-{label}")).exists());
    }
    assert!(text.contains("answer it through weksa loop relower"), "{text}");

    // Answer every draw through relower's door; from here the only thing that can refuse is the argument.
    let o = weksa(
        d.path(),
        &["loop", "relower", "canaryroot", "--round", "1", "--lowerer", "x", "--arm", "p1", "--ollama-url", &url],
    );
    assert_eq!(o.status.code(), Some(3), "{}", out(&o));
    let digests: Vec<String> = out(&o)
        .lines()
        .filter_map(|l| l.strip_prefix("unanswered "))
        .filter(|x| x.len() == 16)
        .map(String::from)
        .collect();
    assert_eq!(digests.len(), 2);
    // `P1` and `a_b` are answered too, so only the label check can refuse them.
    for label in ["p1", "p2", "p3", "p4", "bad", "cand1", "cand2", "P1", "a_b"] {
        std::fs::create_dir_all(root.join(format!("relower-1-{label}"))).unwrap();
        for digest in &digests {
            std::fs::write(root.join(format!("relower-1-{label}/{digest}.answer")), said).unwrap();
        }
    }
    // A draw answered in part.
    std::fs::create_dir_all(root.join("relower-1-part")).unwrap();
    std::fs::write(root.join(format!("relower-1-part/{}.answer", digests[0])), said).unwrap();
    let o = calibrate(&["--prompted", "p1", "--prompted", "p2", "--prompted", "p3", "--prompted", "part"]);
    assert_eq!(o.status.code(), Some(1), "{}", out(&o));
    assert!(out(&o).contains("unanswered part 1") && !out(&o).contains("unanswered p1"), "{}", out(&o));

    // Refusals, every draw answered: the baseline reads, each variant differs by one fault.
    assert!(calibrate(&four).status.success());
    for args in [
        vec!["--prompted", "p1", "--prompted", "p2", "--prompted", "p3"],
        vec!["--prompted", "p1", "--prompted", "p2", "--prompted", "p3", "--prompted", "p3"],
        vec!["--prompted", "p1", "--prompted", "p2", "--prompted", "p3", "--prompted", "p4", "--degraded", "p4"],
        vec!["--prompted", "p1", "--prompted", "p2", "--prompted", "p3", "--prompted", "p4", "--candidate", "bad", "--degraded", "bad"],
        vec!["--prompted", "P1", "--prompted", "p2", "--prompted", "p3", "--prompted", "p4"],
        vec!["--prompted", "a_b", "--prompted", "p2", "--prompted", "p3", "--prompted", "p4"],
        [&four[..], &["--class", "all=item:"]].concat(),
        [&four[..], &["--class", "noequals"]].concat(),
        [&four[..], &["--class", "Old=item:a"]].concat(),
        [&four[..], &["--class", "old=item:a,"]].concat(),
        [&four[..], &["--class", "old=item:a", "--class", "old=item:b"]].concat(),
    ] {
        let o = calibrate(&args);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {}", out(&o));
        assert!(!out(&o).contains("unanswered"), "{args:?} must be refused for itself: {}", out(&o));
    }

    let o = calibrate(
        &[&four[..], &["--degraded", "bad", "--candidate", "cand1", "--candidate", "cand2", "--class", "old=item:daodejing"]].concat(),
    );
    assert!(o.status.success(), "{}", out(&o));
    let text = out(&o);
    assert!(text.starts_with("calibrate draws prompted=4 degraded=1 candidate=2 floor-arms=3 unusable=0"), "{text}");
    assert!(text.contains("calibrate class=all items en-US n=2 skipped=0"), "{text}");
    assert!(text.contains("calibrate class=all prompted trials=20 nogain=20 accepted=0 regressed=0"), "{text}");
    for side in ["r-candidate trials=4", "r-base trials=4", "r-free trials=12"] {
        assert!(text.contains(&format!("calibrate class=all prompted-{side} nogain=")), "{text}");
    }
    assert!(text.contains("calibrate class=old degraded=bad trials=20 regressed=0 offset en-US=+0.0000"), "{text}");
    // The class=all lines in print order: prompted, its three R roles, degraded, pooled candidate, each candidate arm.
    let all: Vec<&str> = text.lines().filter(|l| l.contains("calibrate class=all ")).collect();
    let kinds = ["items", "prompted trials", "prompted-r-candidate", "prompted-r-base", "prompted-r-free", "degraded=bad", "candidate trials", "candidate=cand1", "candidate=cand2"];
    assert_eq!(all.len(), kinds.len(), "{text}");
    for (line, kind) in all.iter().zip(kinds) {
        assert!(line.contains(&format!("class=all {kind}")), "{kind}: {line}");
    }
    assert!(all[7].contains("candidate=cand1 trials=20 nogain=20 accepted=0 regressed=0"), "{}", all[7]);
    for leaked in ["item:daodejing", "packet:", "highest excellence", "canaryroot"] {
        assert!(!text.contains(leaked), "{text}");
    }
}

#[test]
fn loop_ablate_without_the_rounds_answers_says_so() {
    let d = tempfile::tempdir().unwrap();
    open_dao_run(d.path());
    let url = fake_embedder();
    let root = d.path().join("canaryroot");
    let mut run = weksa::run::RunStores::open(&root).unwrap();
    let scorer = weksa::Scorer::new(weksa::OllamaEmbedder::new(&url, &run.record().embedder));
    weksa::run::round(&mut run, &mut DaoModel, &scorer).unwrap();
    let o = weksa(d.path(), &["loop", "ablate", "canaryroot", "--round", "1", "--ollama-url", &url]);
    assert!(!o.status.success());
    let text = out(&o);
    assert!(text.contains("holds no answer") && text.contains("head inventory"), "{text}");
    assert!(!text.contains("would not read"), "{text}");
}

#[test]
fn panel_and_language_are_required() {
    let d = tempfile::tempdir().unwrap();
    dao_stores(d.path());
    // No panel: a run says what it reads, or there is no run.
    let o = weksa(
        d.path(),
        &[
            "loop", "open", "canaryroot", "--label", "smoke", "--answerer", "m",
            "--lowerer-reach", "tool-less-relay",
        ],
    );
    assert!(!o.status.success());
    assert!(out(&o).contains("--panel"), "{}", out(&o));
    assert!(!d.path().join("canaryroot/run.cc").exists());
    // No language: no language is the unmarked one.
    let o = weksa(d.path(), &ADD[..ADD.len() - 2]);
    assert!(!o.status.success());
    assert!(out(&o).contains("--language"), "{}", out(&o));
}

#[test]
fn ontology_admit_and_dump() {
    let d = tempfile::tempdir().unwrap();
    dao_stores(d.path());
    let draft = |name: &str, body: &str| {
        std::fs::write(d.path().join(name), body).unwrap();
    };
    draft(
        "good.json",
        r#"{"entries": [{"layer": "Discourse", "when": [{"slot": "Stance", "feature": "feature:18", "test": {"AtLeast": 600}}], "choice": "SOFTCHOICE", "examples": ["EXAMPLETEXT"]}, {"layer": "Lexicon", "choice": "plain"}]}"#,
    );
    let admit = |file: &str| {
        weksa(
            d.path(),
            &[
                "ontology", "admit", file, "--language", "ja-JP", "--inventory-rev", "1",
                "--model-family", "anthropic", "--generator", "a drafting model",
            ],
        )
    };
    let o = admit("good.json");
    assert!(o.status.success(), "{}", out(&o));
    let o = weksa(d.path(), &["ontology", "dump"]);
    let text = out(&o);
    assert_eq!(text.matches("onto:ja-JP:").count(), 2, "{text}");
    for want in ["onto:ja-JP:1", "onto:ja-JP:2", "Anthropic", "a drafting model", "SOFTCHOICE", "EXAMPLETEXT", "Stance"] {
        assert!(text.contains(want), "{want}: {text}");
    }
    // A second draft numbers on from the language's latest.
    let o = admit("good.json");
    assert!(o.status.success(), "{}", out(&o));
    assert!(out(&weksa(d.path(), &["ontology", "dump"])).contains("onto:ja-JP:4"));
    // A refused draft writes nothing and echoes no choice text.
    draft(
        "bad.json",
        r#"{"entries": [{"layer": "Discourse", "when": [{"slot": "Stance", "feature": "feature:9999", "test": {"AtLeast": 600}}], "choice": "LEAKYCHOICE"}]}"#,
    );
    let before = out(&weksa(d.path(), &["ontology", "dump"]));
    let o = admit("bad.json");
    assert!(!o.status.success());
    assert!(!out(&o).contains("LEAKYCHOICE"), "{}", out(&o));
    assert_eq!(out(&weksa(d.path(), &["ontology", "dump"])), before);
}

#[test]
fn scene_put_and_dump() {
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["nibu", "brokkr"]);
    for step in ["seed", "proof", "speaker-scene"] {
        let o = weksa(d.path(), &["inventory", step]);
        assert!(o.status.success(), "{}", out(&o));
    }
    let mut add = ADD.to_vec();
    add.extend(["--persona", "nibu", "--fixture", "f.yaml", "--author", "Ada Writer"]);
    let o = weksa(d.path(), &add);
    assert!(o.status.success(), "{}", out(&o));
    let put = |group: &str, to: &str, sets: &[&str]| {
        let mut args = vec![
            "scene", "put", "--group", group, "--to", to, "--inventory-rev", "3",
            "--model-family", "anthropic", "--generator", "a scene annotator",
        ];
        for s in sets {
            args.extend(["--set", s]);
        }
        weksa(d.path(), &args)
    };
    let sets = ["relative_status=above", "intimacy=200", "in_group=false"];
    let o = put("scene-1", "unnamed", &sets);
    assert!(o.status.success(), "{}", out(&o));
    let dump = out(&weksa(d.path(), &["scene", "dump"]));
    for want in ["scene:scene-1@1", "rev:3", "Anthropic", "a scene annotator", "entity:nibu->unnamed", "relative_status=above", "intimacy=200", "in_group=false"] {
        assert!(dump.contains(want), "{want}: {dump}");
    }
    // A repeat is unchanged and writes nothing.
    let o = put("scene-1", "unnamed", &sets);
    assert!(out(&o).contains("unchanged"), "{}", out(&o));
    assert_eq!(out(&weksa(d.path(), &["scene", "dump"])), dump);
    // A changed value is the next revision.
    let o = put("scene-1", "unnamed", &["relative_status=level", "intimacy=200", "in_group=false"]);
    assert!(o.status.success(), "{}", out(&o));
    assert!(out(&weksa(d.path(), &["scene", "dump"])).contains("scene:scene-1@2"));
    // An unknown gloss and an unknown group are refused and not echoed.
    for (group, set) in [("scene-1", "canarygloss=1"), ("canarygroup", "intimacy=1")] {
        let before = out(&weksa(d.path(), &["scene", "dump"]));
        let o = put(group, "unnamed", &[set]);
        assert!(!o.status.success());
        assert!(!out(&o).contains("canary"), "{}", out(&o));
        assert_eq!(out(&weksa(d.path(), &["scene", "dump"])), before);
    }
    // A group with two live speakers is refused: multi-party scenes wait.
    let mut two = add.clone();
    let at = two.iter().position(|a| *a == "entity:nibu").unwrap();
    two[at] = "entity:brokkr";
    let at = two.iter().position(|a| *a == "nibu").unwrap();
    two[at] = "brokkr";
    two.retain(|a| *a != "Mind the hatch.");
    let at = two.iter().position(|a| *a == "--text").unwrap() + 1;
    two.insert(at, "Brokkr speaks.");
    let o = weksa(d.path(), &two);
    assert!(o.status.success(), "{}", out(&o));
    let o = put("scene-1", "unnamed", &sets);
    assert!(!o.status.success());
    assert!(!out(&o).contains("scene-1"), "{}", out(&o));
}

#[test]
fn speaker_put_and_dump() {
    let d = tempfile::tempdir().unwrap();
    cast_entities(d.path(), &["nibu", "brokkr"]);
    for step in ["seed", "proof", "speaker-scene"] {
        let o = weksa(d.path(), &["inventory", step]);
        assert!(o.status.success(), "{}", out(&o));
    }
    let put = |entity: &str, feats: &[&str]| {
        let mut args = vec![
            "speaker",
            "put",
            "--entity",
            entity,
            "--inventory-rev",
            "3",
            "--model-family",
            "anthropic",
            "--generator",
            "a speaker annotator",
        ];
        for f in feats {
            args.extend(["--feature", f]);
        }
        weksa(d.path(), &args)
    };
    let feats = ["age_cohort=adult", "education=500"];
    let o = put("entity:nibu", &feats);
    assert!(o.status.success(), "{}", out(&o));
    let dump = out(&weksa(d.path(), &["speaker", "dump"]));
    for want in [
        "speaker:nibu@1",
        "rev:3",
        "Anthropic",
        "a speaker annotator",
        "age_cohort=adult",
        "education=500",
    ] {
        assert!(dump.contains(want), "{want}: {dump}");
    }
    // An identical replay is unchanged and writes nothing.
    let o = put("entity:nibu", &feats);
    assert!(out(&o).contains("unchanged"), "{}", out(&o));
    assert_eq!(out(&weksa(d.path(), &["speaker", "dump"])), dump);
    // A changed value appends the next revision.
    let o = put("entity:nibu", &["age_cohort=elder", "education=500"]);
    assert!(o.status.success(), "{}", out(&o));
    assert!(out(&weksa(d.path(), &["speaker", "dump"])).contains("speaker:nibu@2"));
    // Wrong-slot gloss, unknown gloss, invalid option, and unknown entity are refused without echoing canary tokens.
    for (entity, feat) in [
        ("entity:nibu", "intimacy=100"),
        ("entity:nibu", "canarygloss=1"),
        ("entity:nibu", "age_cohort=canaryopt"),
        ("entity:canary", "education=100"),
    ] {
        let before = out(&weksa(d.path(), &["speaker", "dump"]));
        let o = put(entity, &[feat]);
        assert!(!o.status.success(), "{entity} {feat}");
        assert!(!out(&o).contains("canary"), "{}", out(&o));
        assert_eq!(out(&weksa(d.path(), &["speaker", "dump"])), before);
    }
}

#[test]
fn inventory_admit_numbers_a_draft_and_refuses_an_empty_one() {
    let d = tempfile::tempdir().unwrap();
    assert!(weksa(d.path(), &["inventory", "seed"]).status.success());
    let path = |name: &str, text: &str| {
        let p = d.path().join(name);
        std::fs::write(&p, text).unwrap();
        p.to_str().unwrap().to_owned()
    };
    let before = out(&weksa(d.path(), &["inventory", "dump"]));

    for (name, text) in [("empty.json", "{}"), ("junk.json", "not json at all")] {
        let refused = weksa(d.path(), &["inventory", "admit", &path(name, text)]);
        assert!(!refused.status.success(), "{}", out(&refused));
        assert_eq!(before, out(&weksa(d.path(), &["inventory", "dump"])));
    }

    let draft = path(
        "draft.json",
        r#"{"add":[{"family":"Concept","gloss":"bath_house"},{"family":"Frame","gloss":"fly_a_kite"}]}"#,
    );
    let admitted = weksa(d.path(), &["inventory", "admit", &draft]);
    assert!(admitted.status.success(), "{}", out(&admitted));
    assert!(out(&admitted).contains("admitted rev:2 with 2 entries"));
    let dump = out(&weksa(d.path(), &["inventory", "dump"]));
    assert!(dump.contains("bath_house") && dump.contains("fly_a_kite"), "{dump}");
}

#[test]
fn inventory_admit_cap_is_256_and_a_refusal_writes_nothing() {
    let d = tempfile::tempdir().unwrap();
    assert!(weksa(d.path(), &["inventory", "seed"]).status.success());
    let draft = |name: &str, n: usize| {
        let adds: Vec<String> = (0..n)
            .map(|i| format!(r#"{{"family":"Concept","gloss":"cap_probe_{i}"}}"#))
            .collect();
        let p = d.path().join(name);
        std::fs::write(&p, format!(r#"{{"add":[{}]}}"#, adds.join(","))).unwrap();
        p.to_str().unwrap().to_owned()
    };
    let before = out(&weksa(d.path(), &["inventory", "dump"]));

    let refused = weksa(d.path(), &["inventory", "admit", &draft("over.json", 257)]);
    assert!(!refused.status.success(), "{}", out(&refused));
    assert_eq!(before, out(&weksa(d.path(), &["inventory", "dump"])));

    let admitted = weksa(d.path(), &["inventory", "admit", &draft("cap.json", 256)]);
    assert!(admitted.status.success(), "{}", out(&admitted));
    assert!(out(&admitted).contains("admitted rev:2 with 256 entries"));
}

#[test]
fn corpus_import_labels_spans_and_is_idempotent() {
    let d = tempfile::tempdir().unwrap();
    let work = d.path().join("work.json");
    std::fs::write(
        &work,
        r#"{"slug":"lantern-wager","language":"en-US","admitted_on":"2026-11-13",
        "source":{"PublicDomain":{"work":"The Lantern Wager","author":"A. Invented","edition_url":"https://example.invalid/lantern","licence":"public domain","jurisdiction":"US","translator":"none","edition_year":1890}},
        "cast":[{"entity":"entity:orsa","forms":["Orsa"]},{"entity":"entity:tamsin","forms":["Tamsin","Tam"]}],
        "lines":[{"group":"s1","speaker":"entity:orsa","text":"Tamsin, bring the lantern."},
                 {"group":"s1","speaker":"entity:tamsin","text":"Orsa, I will not."}]}"#,
    )
    .unwrap();
    let names = d.path().join("names.jsonl");
    std::fs::write(
        &names,
        concat!(
            r#"{"line":1,"marked":"[[entity:tamsin|Tamsin]], bring the lantern."}"#, "\n\n",
            r#"{"line":2,"marked":"[[entity:orsa|Orsa]], I will not."}"#, "\n",
        ),
    )
    .unwrap();
    let (w, n) = (work.to_str().unwrap(), names.to_str().unwrap());
    let bare = weksa(d.path(), &["corpus", "import", w, n]);
    assert!(!bare.status.success());
    let flags = ["--model-family", "anthropic", "--generator", "a name annotator"];
    let run = || weksa(d.path(), &[&["corpus", "import", w, n][..], &flags].concat());
    let first = run();
    assert!(first.status.success(), "{}", out(&first));
    let text = out(&first);
    assert!(text.contains("Added item:lantern-wager:1 ") && text.contains("Added item:lantern-wager:2 "), "{text}");
    assert!(text.contains("Added entity:orsa"), "{text}");
    let second = out(&run());
    assert!(second.contains("Unchanged item:lantern-wager:1 ") && !second.contains("Added"), "{second}");
    let dump = out(&weksa(d.path(), &["corpus", "dump"]));
    assert!(dump.contains("by Some(Model"), "{dump}");
}

const LANTERN_CAST: &str = r#""cast":[{"entity":"entity:orsa","forms":["Orsa"]},{"entity":"entity:tamsin","forms":["Tamsin","Tam"]}]"#;
const LANTERN_SOURCE: &str = r#""source":{"PublicDomain":{"work":"The Lantern Wager","author":"A. Invented","edition_url":"https://example.invalid/lantern","licence":"public domain","jurisdiction":"US","translator":"none","edition_year":1890}}"#;

/// Writes a work of `lines` (text per line, all said by Orsa) and an answer of
/// `marked` per line, returns both paths.
fn lantern(dir: &std::path::Path, lines: &[&str], marked: &[&str]) -> (String, String) {
    let ls: Vec<String> = lines
        .iter()
        .map(|t| format!(r#"{{"group":"s1","speaker":"entity:orsa","text":"{t}"}}"#))
        .collect();
    let work = dir.join("w.json");
    std::fs::write(
        &work,
        format!(
            r#"{{"slug":"lantern-wager","language":"en-US","admitted_on":"2026-11-13",{LANTERN_SOURCE},{LANTERN_CAST},"lines":[{}]}}"#,
            ls.join(",")
        ),
    )
    .unwrap();
    let names = dir.join("n.jsonl");
    let rows: Vec<String> = marked
        .iter()
        .enumerate()
        .map(|(i, m)| format!(r#"{{"line":{},"marked":"{m}"}}"#, i + 1))
        .collect();
    std::fs::write(&names, rows.join("\n")).unwrap();
    (work.to_str().unwrap().into(), names.to_str().unwrap().into())
}

const MODEL: [&str; 4] = ["--model-family", "anthropic", "--generator", "a name annotator"];

#[test]
fn a_refused_import_writes_nothing_and_a_redraw_imports() {
    let d = tempfile::tempdir().unwrap();
    let lines = ["Tamsin, bring the lantern.", "Tamsin's lantern, said Orsa."];
    let (w, n) = lantern(d.path(), &lines, &["[[entity:tamsin|Tamsin]], bring the lantern.", "[[entity:tamsin|Tamsin's]] lantern, said Orsa."]);
    let import = |w: &str, n: &str| weksa(d.path(), &[&["corpus", "import", w, n][..], &MODEL].concat());
    let bad = import(&w, &n);
    assert!(!bad.status.success());
    assert_eq!(out(&weksa(d.path(), &["corpus", "dump"])).trim(), "");
    assert!(!d.path().join("e.cc").exists() || EntityStore::open(&d.path().join("e.cc")).unwrap().all().unwrap().is_empty());
    // The redrawn answer, different on line 1 too, imports.
    let (w, n) = lantern(d.path(), &lines, &["Tamsin, bring the lantern.", "[[entity:tamsin|Tamsin]]'s lantern, said Orsa."]);
    let good = import(&w, &n);
    assert!(good.status.success(), "{}", out(&good));
    assert!(out(&good).contains("Added item:lantern-wager:2"));
}

#[test]
fn a_work_repeating_a_line_is_refused_naming_both_lines() {
    let d = tempfile::tempdir().unwrap();
    let (w, n) = lantern(d.path(), &["No, my lord.", "No, my lord!", "Quiet, both of you."], &["No, my lord.", "No, my lord!", "Quiet, both of you."]);
    let o = weksa(d.path(), &[&["corpus", "import", &w, &n][..], &MODEL].concat());
    assert!(!o.status.success());
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(err.contains("item:lantern-wager:2") && err.contains("item:lantern-wager:1"), "{err}");
    assert_eq!(out(&weksa(d.path(), &["corpus", "dump"])).trim(), "");
}

#[test]
fn the_annotator_flags_decide_the_label() {
    let d = tempfile::tempdir().unwrap();
    let (w, n) = lantern(d.path(), &["Quiet, both of you."], &["Quiet, both of you."]);
    let none = weksa(d.path(), &["corpus", "import", &w, &n]);
    assert!(!none.status.success());
    let blank = weksa(d.path(), &["corpus", "import", &w, &n, "--model-family", "anthropic", "--generator", " "]);
    assert!(!blank.status.success());
    assert_eq!(out(&weksa(d.path(), &["corpus", "dump"])).trim(), "");
    let op = weksa(d.path(), &["corpus", "import", &w, &n, "--operator"]);
    assert!(op.status.success(), "{}", out(&op));
    let dump = out(&weksa(d.path(), &["corpus", "dump"]));
    assert!(dump.contains("by Some(Operator)"), "{dump}");
}

#[test]
fn an_import_refused_on_a_cast_entity_leaves_both_stores_untouched() {
    let d = tempfile::tempdir().unwrap();
    // entity:tamsin is already held by a cast origin, so the work's PublicDomain
    // claim on it (cast position 2, after orsa) is refused by EntityStore::put.
    cast_entities(d.path(), &["tamsin"]);
    let (w, n) = lantern(d.path(), &["Quiet, both of you."], &["Quiet, both of you."]);
    let before = std::fs::read(d.path().join("e.cc")).unwrap();
    let o = weksa(d.path(), &[&["corpus", "import", &w, &n][..], &MODEL].concat());
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("a cast entity"), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(std::fs::read(d.path().join("e.cc")).unwrap(), before);
    assert!(!d.path().join("c.cc").exists() || CorpusStore::open(&d.path().join("c.cc")).unwrap().all().unwrap().is_empty());
}
