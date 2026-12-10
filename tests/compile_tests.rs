#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    // Dieser Test schlägt nur dann *erfolgreich* fehl, 
    // wenn der Code in der Datei nicht kompiliert!
    t.compile_fail("tests/ui/catch_multithread_rc_usage.rs");
}
