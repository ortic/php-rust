//! `display_errors` modes (php_get_display_errors_mode).

use php_runtime::run_source;

#[test]
fn display_errors_stdout_means_on() {
    // php_get_display_errors_mode: "stdout" is a named mode meaning On.
    let o = run_source(b"t.php", b"<?php ini_set('display_errors', 'stdout'); echo $x, 'a';").expect("lowers");
    assert_eq!(o.stdout, b"\nWarning: Undefined variable $x in t.php on line 1\na");
    let o = run_source(b"t.php", b"<?php ini_set('display_errors', '0'); echo $x, 'a';").expect("lowers");
    assert_eq!(o.stdout, b"a");
}
