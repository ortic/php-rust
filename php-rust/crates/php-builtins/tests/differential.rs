//! Differential test: builtins' stdout vs the real PHP 8.5.7 CLI (the oracle).
//!
//! Focus is var_dump formatting (incl. shortest-roundtrip floats, INF/NAN/-0)
//! plus the inspection/cast builtins. Snippets are bare PHP run via `php -n -r`;
//! arrays are built with `(array)` casts since array literals are not lowered
//! until step 7. Skipped if no oracle is available.

use std::path::Path;
use std::process::Command;

use php_builtins::registry;
use php_runtime::run_source_with;

const CORPUS: &[&str] = &[
    // zend.exception_string_param_max_len bounds the string args a trace shows
    "function f($s) { throw new Exception; } foreach ([0, 4, 15] as $m) { ini_set('zend.exception_string_param_max_len', (string)$m); try { f('abcdefghijklmnopqrstu'); } catch (Exception $e) { echo strstr($e->getTraceAsString(), 'f('), \"\\n\"; } }",
    // function names are case-insensitive: static, namespaced, spread, dynamic and callback calls of builtins
    "namespace N { echo STRLEN('ab'), Count([1]), StrRev(...['xy']), \\StrToUpper('q'); } namespace { $f = 'StrToUpper'; echo $f('w'), Call_User_Func('STRREV', 'abc'), array_map('UCFirst', ['z'])[0]; var_dump(function_exists('STRLEN'), is_callable('Print_R')); Print_R([1]); }",
    // anonymous class names: parent, else first interface, else `class` (zend_generate_anon_class_name)
    "namespace N; interface I {} foreach ([new class extends \\ArrayObject {}, new class implements \\Countable, I { function count(): int { return 0; } }, new class implements I {}, new class {}] as $o) { echo strtok(get_class($o), \"\\0\"), (new \\ReflectionClass($o))->isAnonymous() ? '+' : '-', ' '; }",
    // var_dump scalars + int/float result types
    "var_dump(42);",
    "var_dump(-7);",
    "var_dump(0);",
    "var_dump(1.5);",
    "var_dump(1.0);",
    "var_dump(100.0);",
    "var_dump(0.1 + 0.2);",
    "var_dump(1 / 3);",
    "var_dump(1e20);",
    "var_dump(1e-7);",
    "var_dump(-0.0);",
    "var_dump(1e308 * 10);",                  // INF
    "var_dump(-1e308 * 10);",                 // -INF
    "var_dump((1e308 * 10) - (1e308 * 10));", // NAN
    "var_dump(true);",
    "var_dump(false);",
    "var_dump(null);",
    "var_dump('hello');",
    "var_dump('');",
    "var_dump(1, 'x', true, null);",
    // var_dump arrays via (array) cast
    "var_dump((array)5);",
    "var_dump((array)'x');",
    "var_dump((array)null);",
    // var_dump array literals (step 7): recursive + nested + keyed
    "var_dump([1, 'two', 3.5]);",
    "var_dump(['a' => 1, 'b' => [2, 3]]);",
    "var_dump([]);",
    "var_dump(['x' => true, 'y' => null]);",
    "var_dump([5 => 'a', 'b', 10 => 'c', 'd']);",
    "$a = [1, 2]; $a[] = 3; unset($a[0]); var_dump($a);",
    // strlen / gettype
    "echo strlen('hello');",
    "echo strlen('');",
    "echo strlen(12345);",
    "echo gettype(1), '/', gettype(1.5), '/', gettype('x'), '/', gettype(true), '/', gettype(null);",
    // is_* predicates
    "var_dump(is_int(1), is_int(1.0), is_string('a'), is_bool(true), is_null(null), is_float(1.5));",
    "var_dump(is_array((array)1), is_scalar(1), is_scalar((array)1));",
    "var_dump(is_numeric('123'), is_numeric('1.5e3'), is_numeric('12abc'), is_numeric('abc'), is_numeric(42));",
    // value casts
    "echo intval('42abc'), '/', intval(3.9);",
    "echo floatval('1.5x');",
    "var_dump(strval(42), strval(1.5), strval(true));",
    "var_dump(boolval(0), boolval('a'), boolval(''));",
    // SplFileObject line iteration (flags, trailing "" line, seek/key counting)
    r#"$f = new SplTempFileObject(); $f->fwrite("a\nb\r\n\nc\n"); foreach ([0, 1, 2, 4, 5, 7] as $fl) { $f->setFlags($fl); foreach ($f as $k => $l) { echo $k, json_encode($l); } echo '|'; }"#,
    r#"$f = new SplTempFileObject(); $f->fwrite("a\nb\n\nc\n"); foreach ([0, 2, 3, 9] as $s) { $f->seek($s); echo $f->key(), json_encode($f->current()), json_encode($f->valid()); } $f->rewind(); echo json_encode($f->fgets()), $f->key(); $f->next(); echo $f->key(), json_encode((string) $f);"#,
    // READ_CSV records spanning lines, SKIP_EMPTY, stored CSV control
    r#"$f = new SplTempFileObject(); $f->fwrite("a,\"b\nc\"\n1;2\n\nx\n"); foreach ([8, 8 | 1 | 4, 8 | 2 | 4] as $fl) { $f->setFlags($fl); foreach ($f as $k => $r) { echo $k, json_encode($r); } echo '|'; } $f->setCsvControl(';', '"', ''); $f->setFlags(0); $f->rewind(); echo json_encode($f->fgetcsv()), json_encode($f->fgetcsv());"#,
    // named args skipping defaulted params (Laravel ValidationRuleParser)
    r#"echo json_encode(str_getcsv('a,"b\"c",d', escape: '\\')), json_encode(str_getcsv("'a;b';c", ';', escape: '', enclosure: "'"));"#,
    // htmlspecialchars/htmlentities: double_encode per doctype table, UTF-8 validation
    r#"foreach (["é&amp;&lt;&#39;&bogus;&nbsp;&Alpha;&apos;&x;", "a\x80b", "x\xE2\x82y", "\xED\xA0\x80z", "\xF4\x90\x80\x80"] as $s) foreach ([ENT_QUOTES | ENT_SUBSTITUTE, ENT_QUOTES, ENT_QUOTES | ENT_IGNORE, ENT_QUOTES | ENT_XML1 | ENT_SUBSTITUTE] as $f) echo bin2hex(htmlspecialchars($s, $f, null, false)), ',', bin2hex(htmlentities($s, $f, 'UTF-8', false)), ' ';"#,
    // named args skipping defaulted json/html params
    r#"echo json_encode(json_decode('{"a":{"b":1}}', flags: JSON_OBJECT_AS_ARRAY)), json_encode(['a' => 1], depth: 1), htmlspecialchars("<'é&amp;", double_encode: false), str_pad('a', 4, pad_type: STR_PAD_LEFT), substr_count('aXbXc', 'X', length: 3);"#,
    // DateTime::createFromFormat returns the called class (Carbon::instance)
    r#"class A extends DateTime { static function mk() { return parent::createFromFormat('U', '0'); } } class B extends A {} class I extends DateTimeImmutable {} echo get_class(A::mk()), get_class(B::mk()), get_class(B::createFromFormat('Y', '2020')), get_class(I::createFromFormat('!d/m/Y', '04/03/2026')), I::createFromFormat('Y-m-d H:i:s', '2026-03-04 05:06:07', new DateTimeZone('Europe/Zurich'))->format('c');"#,
    // openssl symmetric ciphers (AES family, pure-Rust; Laravel's Encrypter)
    r#"$k = str_repeat('k', 32); $iv = str_repeat('i', 16); $d = 'The quick brown fox jumps over the lazy dog!'; foreach (['aes-128-cbc', 'AES-192-CBC', 'aes-256-ecb', 'aes-256-ctr', 'aes-256-ofb', 'aes-256-cfb', 'aes-256-cfb8', 'aes-128-cfb1', 'aes128'] as $c) { $n = openssl_cipher_iv_length($c); $e = openssl_encrypt($d, $c, $k, 0, substr($iv, 0, $n)); echo $c, $n, openssl_cipher_key_length($c), ' ', $e, ' ', openssl_decrypt($e, $c, $k, 0, substr($iv, 0, $n)) === $d ? 'ok' : 'BAD', "\n"; }"#,
    r#"$k = 'short'; $d = str_repeat('a', 32); foreach ([[str_repeat('g', 12), 16, ''], ['abcd', 8, 'aad'], [str_repeat('n', 16), 3, 'x']] as [$n, $tl, $aad]) { $t = null; $e = openssl_encrypt($d, 'aes-256-gcm', $k, OPENSSL_RAW_DATA, $n, $t, $aad, $tl); echo bin2hex($e), ' ', bin2hex($t), ' ', var_export(openssl_decrypt($e, 'aes-256-gcm', $k, OPENSSL_RAW_DATA, $n, $t, $aad), true), ' ', var_export(openssl_decrypt($e, 'aes-256-gcm', $k, OPENSSL_RAW_DATA, $n, strrev($t), $aad), true), "\n"; }"#,
    r#"$k = str_repeat('k', 32); $iv = str_repeat('i', 16); echo bin2hex(openssl_encrypt(str_repeat('a', 32), 'aes-256-cbc', $k, OPENSSL_ZERO_PADDING | OPENSSL_RAW_DATA, $iv)), var_export(openssl_encrypt('abc', 'aes-256-cbc', $k, OPENSSL_ZERO_PADDING, $iv), true), var_export(openssl_decrypt(str_repeat('z', 16), 'aes-256-cbc', $k, OPENSSL_RAW_DATA, $iv), true), bin2hex(openssl_decrypt(openssl_encrypt('hi', 'aes-256-cbc', $k, 1, $iv), 'aes-256-cbc', $k, 3, $iv)), bin2hex(openssl_encrypt('', 'aes-128-gcm', $k, 0, str_repeat('g', 12), $t)), bin2hex($t);"#,
    // nested writes through ArrayAccess builtins (Laravel's WeakMap caches)
    r#"$m = new WeakMap; $o = new stdClass; $m[$o] = []; $m[$o]['k'][] = 1; $m[$o]['k'][] = 2; echo json_encode($m[$o]);"#,
    r#"$a = new ArrayObject(['x' => []]); $a['x']['y'] = 3; unset($a['x']['y']); $a['x']['z'] = 4; echo json_encode($a->getArrayCopy());"#,
    // /x keeps whitespace and # inside a class literal (Blade @foreach scan)
    r#"preg_match_all('/\B@(\w+)([ \t]*)(\( ( [\S\s]*? ) \))?/x', "@foreach (\$a as \$b) @if(\$c)", $m); echo json_encode($m); preg_match_all('/[# ]+/x', 'a #b', $m); echo json_encode($m);"#,
    // named groups + numbered/relative subroutine calls (Blade component tags)
    r#"var_dump(preg_match('/(?<n>a)(\((?:(?>[^()]+)|(?-1))*\))(x)?/', 'a(b(c)d)', $m)); echo json_encode($m); var_dump(preg_match('/(?<n>a)(\((?:[^()]|(?2))*\))/', 'a(())', $m)); echo json_encode($m);"#,
    // byte $offset into a non-/u subject with high bytes (Carbon isoFormat \G walk)
    r#"var_dump(preg_match('/\G(M|D)/', "年M月D日", $m, PREG_OFFSET_CAPTURE, 7)); var_dump($m); var_dump(preg_match_all('/a*/', "\xe9aaab", $m, PREG_OFFSET_CAPTURE, 1)); var_dump($m); var_dump(preg_match_all('/a/', 'aa', $m, 0, 9), $m, preg_last_error());"#,
    // `clone $s ??= x` is `clone ($s ??= x)`; preg_match skipping &$matches by name
    r#"class K { private $tr; function g() { static $s; $this->tr ??= clone $s ??= new ArrayObject([2]); return [$this->tr !== $s, count($s)]; } } var_dump((new K)->g()); $x = null; $y = clone $x ??= new ArrayObject([9]); var_dump($x !== $y); var_dump(preg_match('/\G(b)/', "ab", offset: 1), preg_match_all('/b/', "abab", offset: 2), preg_match('/b/', "abab", flags: PREG_OFFSET_CAPTURE, offset: 2));"#,
    // a weak-mode coercion deprecation is reported on the callee's declaration line
    r#"set_error_handler(function ($n, $m, $f, $l) { echo "$m @$l\n"; return true; });
    function _of(int|string $v) {
        return $v;
    }
    var_dump(_of(1.5));"#,
    // (?n) / n modifier, dynamic preg_match with &$m in a spread, refs survive array spread, setTime microseconds
    r#"var_dump(preg_match("/(a)(?<x>b)/n", "ab", $m), $m, preg_match("/(?n)(a)|(?-n)(b)/", "b", $m2), $m2, preg_match("/(?n:(a))(b)/", "ab", $m3), $m3); $f = 'preg_match'; $args = ['/(b)/', 'abc', &$mm, PREG_OFFSET_CAPTURE]; var_dump($f(...$args), $mm); $x = 1; $a = [&$x, 2]; $b = [...$a]; $b[0] = 5; var_dump($x); echo (new DateTime('2024-01-01'))->setTime(1, 2, 3, 1500000)->format('H:i:s.u');"#,
    // zone abbreviations and zone tokens inside date strings (timelib's table)
    r#"foreach (['2017-07-12 10:00 CET', '2017-07-12 10:00 cest', '2017-07-12 10:00 (PDT)', '2017-01-12 10:00 America/New_York', '2017-07-12 10:00 GMT-0330', '2017-05-12 23:11:00 GMT+2', '2017-07-12 Europe/Paris +1 day'] as $s) { $d = new DateTime($s); echo $d->format('c e T I'), ' ', strtotime($s), "\n"; } $z = new DateTimeZone('est'); echo $z->getName(), ' ', $z->getOffset(new DateTime('@0')), "\n";"#,
    // defined()/constant() accept one leading namespace separator
    r#"const _K = 3; var_dump(defined('\PHP_VERSION'), defined('\_K'), defined('\\'), constant('\PHP_EOL') === PHP_EOL, constant('\_K'));"#,
    // #[\Deprecated] on functions, methods and closures: E_USER_DEPRECATED at the caller's line
    r#"set_error_handler(function ($n, $m, $f, $l) { echo "$n $m @$l\n"; return true; });
    #[\Deprecated] function a() { echo "a\n"; }
    #[\Deprecated("use b2", since: "1.2")] function b() {}
    #[\Deprecated(message: "")] function e() {}
    class K { #[\Deprecated(since: "x")] public function m() { return function () { return #[\Deprecated] function () {}; }; } }
    a(); b(); e();
    $c = (new K)->m(); $c()(); function h() { (#[\Deprecated] function () {})(); } h();"#,
    // #[\Deprecated] generators report at the call (before the body runs); arrow functions keep their attributes
    r#"set_error_handler(function ($n, $m, $f, $l) { echo "$n $m @$l\n"; return true; });
    #[\Deprecated(since: "2")] function g() { echo "body\n"; yield 1; }
    #[Attribute] class A { function __construct(public $v = 0) {} }
    $gen = g(); echo "made\n"; foreach ($gen as $v) echo $v, "\n";
    function h() { $f = #[A(5)] #[\Deprecated("x")] fn($x) => $x * 2; echo $f(4), "\n"; foreach ((new ReflectionFunction($f))->getAttributes() as $a) echo $a->getName(), "\n"; } h();"#,
    // #[\Deprecated] class constants raise on every read (not via Reflection); internal ones are E_DEPRECATED
    r#"set_error_handler(function ($n, $m, $f, $l) { echo "$n $m @$l\n"; return true; });
    class K { #[\Deprecated("use B")] const A = 1; #[\Deprecated(since: "2")] public const C = self::A + 1; const B = 2; }
    interface I { #[\Deprecated] const X = 'x'; }
    var_dump(K::A, K::C, I::X); $k = 'K'; var_dump($k::A, constant('K::A'), defined('K::A'));
    $r = new ReflectionClassConstant('K', 'A'); var_dump($r->isDeprecated(), $r->getValue());
    echo DateTime::RFC7231, "\n"; var_dump((new ReflectionClassConstant('DateTimeInterface', 'RFC7231'))->isDeprecated());"#,
    // Reflection objects show only php's props (name/class): the prelude's `__` slots stay hidden everywhere
    r#"function f(int $a = 1, string ...$r): ?int { return 1; }
$rf = new ReflectionFunction('f'); $p = $rf->getParameters()[0];
print_r($rf); echo "\n"; var_export($rf); echo "\n"; var_dump($p, $p->getType(), (new ReflectionClass('ArrayObject'))->getMethod('count'));
var_dump((array)$p, get_object_vars($p->getType())); echo json_encode([$p, $rf->getReturnType()]), "\n";
foreach ($rf as $k => $v) echo "it $k\n";
print_r(new ReflectionClassConstant("DateTimeInterface", "ATOM")); echo "\n";
$r = new ReflectionFunction('strlen'); var_dump($r); var_dump((array)$r); echo json_encode($r), "\n"; var_dump(get_object_vars($r));
$m = new ReflectionMethod('ArrayObject', 'count'); var_dump($m);
var_dump(new ReflectionClass('ArrayObject'), new ReflectionProperty('Exception', 'message'));"#,
    // ReflectionMethod::$class is the DECLARING class; invoke/static still use the reflected one
    r#"class P { function f() {} } class C extends P {} class E extends Exception {}
trait T { static function s() { return static::class; } private function p() { return 'p'; } } class U { use T; } class V extends U {}
foreach ([['C', 'f'], ['E', 'getMessage'], ['V', 's'], ['V', 'p']] as [$c, $m]) { $r = new ReflectionMethod($c, $m); echo $r->class, ' ', $r->getDeclaringClass()->name, "\n"; }
echo (new ReflectionMethod('V', 's'))->invoke(null), ' ', (new ReflectionMethod('V', 'p'))->invoke(new V), "\n";
echo count(array_filter((new ReflectionClass('V'))->getMethods(), fn($m) => $m->class === 'V')), "\n";"#,
    // isInstantiable: no interface/trait/abstract/enum, and only a public constructor; WeakReference's public ctor throws
    r#"abstract class A {} interface I {} trait T {} enum E { case X; }
class Pub { function __construct() {} } class Priv { private function __construct() {} } class Prot { protected function __construct() {} } class Kid extends Priv {} class N {}
foreach (['A', 'I', 'T', 'E', 'Pub', 'Priv', 'Prot', 'Kid', 'N', 'Generator', 'stdClass', 'WeakReference'] as $c) echo $c, ' ', var_export((new ReflectionClass($c))->isInstantiable(), true), "\n";
try { new WeakReference; } catch (Error $e) { echo $e->getMessage(), "\n"; }
$o = new stdClass; $w = WeakReference::create($o); var_dump($w->get() === $o); unset($o); var_dump($w->get());"#,
    // ReflectionMethod on an unknown class names the class, not the method
    r#"set_error_handler(function ($n, $m) { echo "E$n $m\n"; return true; }); interface I {} trait T {} enum E {} class C {}
foreach (['NoSuch\X', 'I', 'T', 'E', 'C'] as $c) { try { new ReflectionMethod($c, 'm'); } catch (Exception $e) { echo $e->getMessage(), "\n"; } }
try { new ReflectionMethod('Zz::m'); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
try { new ReflectionMethod('Zz'); } catch (Exception $e) { echo $e->getMessage(), "\n"; } echo (new ReflectionMethod('ArrayObject::count'))->class, "\n";"#,
    // quantified lookarounds (and groups of only lookarounds) compile like PCRE2
    r#"foreach (['/(?!)++|a/', '/(?!b)*a/', '/(?=a)++a/', '/(?:(?!))?a/', '/(?:(?=a)(?!b))+a/', '/x(?<=x){2}a/', '/(?:x(?!))?a/'] as $rx) { var_dump(preg_match_all($rx, "aaxa", $m), $m[0]); }"#,
    // PCRE keeps the empty match where a non-empty one ended (Rust iterators skip it)
    r#"echo preg_replace('/a*/', '-', 'baac'), ' ', json_encode(preg_split('/a*/', 'baac')), ' ', preg_replace_callback('/a*/', fn($m) => "[$m[0]]", 'baac'), ' ', preg_replace('/\d*/', '#', 'x12y', 2), "\n";
preg_match_all('/a*/', 'baac', $m, PREG_OFFSET_CAPTURE); echo json_encode($m), ' ', preg_match_all('/\n|(?:a*+)++/', "\r\naab"), ' ', preg_match_all('/^a*/m', "aa\nb"), "\n";"#,
    // an undefined constant of a known class is a run-time error, so a guarded read compiles
    r#"class K { const A = 1; } enum E: string { case A = 'a'; const C = self::A; }
function f($x) { return defined('ArrayObject::NONE') && \ArrayObject::NONE == $x ? 'n' : (defined('K::B') ? K::B : 'ok'); }
function h() { return K::NOPE; } echo f(1), ' ', json_encode([E::A->value, E::C->name]), "\n";
try { h(); } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }"#,
    // Reflection reads of static properties run a pending (array) default first; parent privates are not listed
    r#"class A { private static $s = [1 => ['x']]; protected static $t = 't'; public static $o = [A::class => 1]; } class B extends A { public static $b = [2, 3]; }
echo json_encode((new ReflectionProperty('A', 's'))->getValue()), ' ', json_encode((new ReflectionClass('B'))->getStaticProperties()), ' ', json_encode((new ReflectionClass('B'))->getStaticPropertyValue('b')), "\n";
$r = new ReflectionProperty('A', 's'); $r->setValue(null, [2]); echo json_encode($r->getValue()), "\n";"#,
    // possessive counted repetition `X{n,m}+` never gives back (not `(?:X{n,m})+`)
    r#"foreach (['/^\d{1,3}+,/', '/^(?:\d{1,3}+)?,/', '/^\d{1,3}+\d/', '/(?:ab){1,2}+b/', '/^-?(?:\d{1,3}+)?(?:(?:,\d{3})++|\d*+)(?:\.\d*+)?$/'] as $rx) { echo preg_match($rx, '-123456,789.66'), preg_match($rx, '123456,'), preg_match($rx, '1,234.5'), ' '; } echo "\n";"#,
    // inside a running error handler, only a handler it installs itself sees nested diagnostics
    r#"set_error_handler(function ($n, $m) {
    echo "outer: $m\n";
    set_error_handler(static function () {}); try { $p = @unserialize('xx'); $q = unserialize('yy'); } finally { restore_error_handler(); }
    set_error_handler(function ($n2, $m2) { echo "inner: $m2\n"; return true; }); echo $undefinedInner; restore_error_handler();
    if ($m === 'keep') { set_error_handler(function ($n3, $m3) { echo "kept: $m3\n"; return true; }); }
    return true;
});
trigger_error('dep', E_USER_DEPRECATED); echo $undefinedOuter; trigger_error('keep', E_USER_NOTICE); trigger_error('after', E_USER_NOTICE);
restore_error_handler(); var_dump(set_error_handler(null)); echo "end\n";"#,
    // a global minted at run time must not take the script's hidden temp slots
    r#"class S { public static $a = []; } $w = 'x';
for ($i = 0; $i < 3; $i++) { switch ($w) { case 'x': S::$a[] = 'abcd'; $GLOBALS['q' . $i] = $i; break; } }
echo count(S::$a), $w, $GLOBALS['q' . 0], $GLOBALS['q' . 2], count(S::$a), "\n";"#,
];

fn oracle_path() -> Option<String> {
    if let Ok(p) = std::env::var("PHP_ORACLE") {
        if Path::new(&p).exists() {
            return Some(p);
        }
    }
    // Project oracle first (the reference build every gate uses), then the
    // legacy /tmp build.
    for default in ["/opt/homebrew/opt/php/bin/php", "/tmp/php-src/sapi/cli/php"] {
        if Path::new(default).exists() {
            return Some(default.to_string());
        }
    }
    None
}

fn oracle_stdout(php: &str, code: &str) -> Vec<u8> {
    Command::new(php)
        .arg("-n")
        .arg("-r")
        .arg(code)
        .output()
        .expect("spawn oracle")
        .stdout
}

#[test]
fn builtins_match_oracle() {
    let Some(php) = oracle_path() else {
        // Audit Sol 2026-07-30 P1.2: senza oracle questo test era un
        // FALSO VERDE (return = "ok" senza confronti). Ora fallisce
        // forte; PHPR_ALLOW_MISSING_ORACLE=1 e' l'escape ESPLICITO
        // per ambienti senza oracle (CI job non-differential).
        if std::env::var_os("PHPR_ALLOW_MISSING_ORACLE").is_some() {
            eprintln!("SKIPPED-BY-ENV: differential senza oracle");
            return;
        }
        panic!("PHP oracle non trovato: set PHP_ORACLE (o installa l'oracle brew); PHPR_ALLOW_MISSING_ORACLE=1 per saltare ESPLICITAMENTE");
};

    let reg = registry();
    let mut mismatches = Vec::new();
    for code in CORPUS {
        let expected = oracle_stdout(&php, code);
        let wrapped = format!("<?php {code}");
        let got = match run_source_with(b"diff.php", wrapped.as_bytes(), &reg) {
            Ok(o) if o.fatal.is_none() => o.stdout,
            Ok(o) => {
                mismatches.push(format!("{code}\n  evaluator fatal: {:?}", o.fatal));
                continue;
            }
            Err(e) => {
                mismatches.push(format!("{code}\n  lower error: {e}"));
                continue;
            }
        };
        if got != expected {
            mismatches.push(format!(
                "{code}\n  oracle:    {:?}\n  evaluator: {:?}",
                String::from_utf8_lossy(&expected),
                String::from_utf8_lossy(&got)
            ));
        }
    }

    assert!(
        mismatches.is_empty(),
        "{} / {} differential mismatches:\n{}",
        mismatches.len(),
        CORPUS.len(),
        mismatches.join("\n")
    );
}
