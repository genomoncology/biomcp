//! Recording reads keep their source snapshot through a competing sync.
use super::*;

pub(super) fn record_while_cache_refreshes(
    server: &support::Server,
    b: &Bundle<Gene>,
    initial: &Fetch,
    record: &Fetch,
) {
    let leg = record.leg(b.spec, record.deadline(machine_wait(CAPTURE_WAIT)));
    std::thread::scope(|scope| {
        let call = scope.spawn(|| leg.rows(b, Find::Exact(KeyKind::Symbol, "NEW")));
        let request = server.next();
        assert!(
            !request.text.to_ascii_lowercase().contains("if-"),
            "the first recording request must bypass cached validators"
        );
        request.respond(200, "", "symbol\tband\tname\nNEW\t9p\t\"tab\\line\"\n");
        assert_eq!(
            call.join().unwrap().unwrap().len(),
            1,
            "the first recording read must return the newly downloaded row"
        );
    });
    let live = initial.leg(b.spec, initial.deadline(machine_wait(CAPTURE_WAIT)));
    assert_eq!(
        live.rows(b, Find::Exact(KeyKind::Symbol, "NEW"))
            .unwrap()
            .len(),
        1,
        "the recording must publish its first download to the ordinary cache"
    );
    sync_reply(initial, b, server, 200, "", TSV).unwrap();
    assert_eq!(
        leg.rows(b, Find::Exact(KeyKind::Symbol, "NEW"))
            .unwrap()
            .len(),
        1,
        "the recording must keep returning the recorded rows after a separate sync"
    );
    assert_eq!(
        live.rows(b, Find::Exact(KeyKind::Symbol, "BRAF"))
            .unwrap()
            .len(),
        1,
        "the recording must leave the independently published rows in the ordinary cache"
    );
}
