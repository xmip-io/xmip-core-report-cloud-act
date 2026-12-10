use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::regulation::Regulations;

use crate::CloudAct;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(CloudAct))
            .expect("held"),
    );
}

#[test]
fn it_asks_the_four_each_citing_its_own() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&CloudAct);
    assert!(probed.title().contains("2713"), "{}", probed.title());
    let rows: Vec<_> = probed.rows().collect();
    assert_eq!(
        rows.iter().map(|row| row.name).collect::<Vec<_>>(),
        [
            "Where what Xmip keeps is kept",
            "Who holds the keys",
            "Where Messages are sent",
            "Nothing sent unasked",
        ]
    );
    assert!(
        rows.iter().all(|row| row.citation.starts_with("18 U.S.C.")),
        "{rows:?}"
    );
}
