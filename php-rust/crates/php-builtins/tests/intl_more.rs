//! More ext/intl and extension-table cases (intl.rs is at its line cap);
//! same harness: expectations are php 8.5 + ICU 78.2 output, verbatim.
use php_builtins::registry;
use php_runtime::run_source_with;

fn run(code: &str) -> String {
    let src = format!("<?php {code}");
    let o = run_source_with(b"intl.php", src.as_bytes(), &registry()).expect("lowers");
    assert!(o.fatal.is_none(), "fatal: {:?}", o.fatal);
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn msgfmt_named_integer_is_int64() {
    // msgformat_helpers.cpp: a NAMED `{x,number,integer}` (exact style text)
    // converts to int64 (floats and numeric strings truncate, too large floats
    // fail); numbered ones use ICU's int32; other styles stay doubles.
    let out = run(r#"
foreach (["{a,number,integer}", "{a,number, integer }", "{0,number,integer}", "{a,number,INTEGER}"] as $p)
  foreach ([1336317965.5, "7.9 x", "-2.5", 2**62, 1e30] as $v) { $r = MessageFormatter::formatMessage("en_US", $p, $p[1] === '0' ? [$v] : ['a' => $v]); var_dump($r, intl_get_error_message()); }
"#);
    assert_eq!(out, r#"string(13) "1,336,317,965"
string(12) "U_ZERO_ERROR"
string(1) "7"
string(12) "U_ZERO_ERROR"
string(2) "-2"
string(12) "U_ZERO_ERROR"
string(25) "4,611,686,018,427,387,904"
string(12) "U_ZERO_ERROR"
bool(false)
string(134) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ILLEGAL_ARGUMENT_ERROR"
string(13) "1,336,317,966"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ZERO_ERROR"
string(1) "8"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ZERO_ERROR"
string(2) "-2"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ZERO_ERROR"
string(25) "4,611,686,018,427,388,000"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ZERO_ERROR"
string(41) "1,000,000,000,000,000,000,000,000,000,000"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ZERO_ERROR"
string(13) "1,336,317,965"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ZERO_ERROR"
string(1) "7"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ZERO_ERROR"
string(2) "-2"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 64 bit integer argument: U_ZERO_ERROR"
bool(false)
string(136) "MessageFormatter::formatMessage(): Found PHP integer with absolute value too large for 32 bit integer argument: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(134) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 32 bit integer argument: U_ILLEGAL_ARGUMENT_ERROR"
string(13) "1,336,317,966"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 32 bit integer argument: U_ZERO_ERROR"
string(1) "8"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 32 bit integer argument: U_ZERO_ERROR"
string(2) "-2"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 32 bit integer argument: U_ZERO_ERROR"
string(25) "4,611,686,018,427,388,000"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 32 bit integer argument: U_ZERO_ERROR"
string(41) "1,000,000,000,000,000,000,000,000,000,000"
string(122) "MessageFormatter::formatMessage(): Found PHP float with absolute value too large for 32 bit integer argument: U_ZERO_ERROR"
"#);
}

#[test]
fn extension_tables_and_reflection_extension_names() {
    // get_extension_funcs() and Reflection*::getExtension[Name]() from the
    // generated table in vm/ext_table.rs (only names phpr defines).
    let out = run(r#"
var_dump(get_extension_funcs("Reflection"), get_extension_funcs("nope"), get_extension_funcs("CORE") === get_extension_funcs("Core"));
try { get_extension_funcs(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
$r = new ReflectionFunction("strlen"); var_dump($r->getExtensionName(), $r->getExtension()?->getName());
$f = function(){}; var_dump((new ReflectionFunction($f))->getExtensionName(), (new ReflectionFunction($f))->getExtension());
var_dump((new ReflectionClass("ArrayObject"))->getExtensionName(), (new ReflectionMethod("ArrayObject", "count"))->getExtensionName(), (new ReflectionClass("stdClass"))->getExtensionName());
class U {} var_dump((new ReflectionClass("U"))->getExtensionName(), (new ReflectionClass("U"))->getExtension());
echo implode(",", array_keys((new ReflectionExtension("ctype"))->getFunctions())), "\n";
print_r((new ReflectionExtension("json"))->getClassNames()); print_r(array_keys((new ReflectionExtension("json"))->getClasses()));
var_dump((new ReflectionFunction('numfmt_create'))->getExtensionName(), (new ReflectionClass('NumberFormatter'))->getExtensionName(), (new ReflectionClass('IntlChar'))->getExtension()->getName());
echo implode(',', get_extension_funcs('ctype')), "\n", count(get_extension_funcs('intl')), ' ', count(get_extension_funcs('json')), "\n";
"#);
    assert_eq!(out, r#"bool(false)
bool(false)
bool(true)
get_extension_funcs() expects exactly 1 argument, 0 given
string(4) "Core"
string(4) "Core"
bool(false)
NULL
string(3) "SPL"
string(3) "SPL"
string(4) "Core"
bool(false)
NULL
ctype_alnum,ctype_alpha,ctype_cntrl,ctype_digit,ctype_lower,ctype_graph,ctype_print,ctype_punct,ctype_space,ctype_upper,ctype_xdigit
Array
(
    [0] => JsonSerializable
    [1] => JsonException
)
Array
(
    [0] => JsonSerializable
    [1] => JsonException
)
string(4) "intl"
string(4) "intl"
string(4) "intl"
ctype_alnum,ctype_alpha,ctype_cntrl,ctype_digit,ctype_lower,ctype_graph,ctype_print,ctype_punct,ctype_space,ctype_upper,ctype_xdigit
187 5
"#);
}

#[test]
fn intl_error_reset_before_zpp() {
    // Most ext/intl functions clear the global error before parsing their
    // arguments (*_METHOD_INIT_VARS), so a TypeError/ArgumentCountError leaves
    // U_ZERO_ERROR; grapheme_*, IntlChar and transliterator_transliterate keep it.
    let out = run(r#"
ini_set('intl.use_exceptions', 0);
$calls = [
  fn() => intlcal_get([], 1), fn() => collator_create([]), fn() => numfmt_create([], 1), fn() => grapheme_strlen([]),
  fn() => locale_get_primary_language([]), fn() => new MessageFormatter([], 'x'), fn() => MessageFormatter::create('en'),
  fn() => IntlTimeZone::createTimeZone([]), fn() => new IntlGregorianCalendar([], 'en'), fn() => normalizer_normalize([]),
  fn() => locale_compose(), fn() => IntlChar::ord([]), fn() => transliterator_transliterate([], 'a'), fn() => grapheme_str_split([]),
  fn() => IntlCalendar::fromDateTime([]),
];
foreach ($calls as $i => $c) {
  @numfmt_create('en', 999);
  try { $c(); echo "$i ok"; } catch (Throwable $e) { echo "$i ", get_class($e); }
  echo ' ', intl_get_error_code(), ' ', intl_get_error_message(), "\n";
}
"#);
    assert_eq!(out, r#"0 TypeError 0 U_ZERO_ERROR
1 TypeError 0 U_ZERO_ERROR
2 TypeError 0 U_ZERO_ERROR
3 TypeError 16 numfmt_create(): number formatter creation failed: U_UNSUPPORTED_ERROR
4 TypeError 0 U_ZERO_ERROR
5 TypeError 0 U_ZERO_ERROR
6 ArgumentCountError 0 U_ZERO_ERROR
7 TypeError 0 U_ZERO_ERROR
8 TypeError 0 U_ZERO_ERROR
9 TypeError 0 U_ZERO_ERROR
10 ArgumentCountError 0 U_ZERO_ERROR
11 TypeError 16 numfmt_create(): number formatter creation failed: U_UNSUPPORTED_ERROR
12 TypeError 0 U_ZERO_ERROR
13 TypeError 16 numfmt_create(): number formatter creation failed: U_UNSUPPORTED_ERROR
14 TypeError 0 U_ZERO_ERROR
"#);
}

#[test]
fn intlchar_error_state() {
    // IntlChar methods never reset the global error up front: digit() and the
    // property-name lookups set a message, charFromName()/getFC_NFKC_Closure()
    // only (re)set the code, and convert_cp failures honour use_exceptions.
    let out = run(r#"
function e($v) { echo json_encode($v), " ", intl_get_error_code(), " ", intl_get_error_message(), "\n"; }
e(IntlChar::digit("a", 1)); e(IntlChar::forDigit(3)); e(IntlChar::getPropertyName(9999)); e(IntlChar::getPropertyValueName(IntlChar::PROPERTY_BLOCK, 99999));
e(IntlChar::charFromName("NOPE")); e(IntlChar::charFromName("LATIN CAPITAL LETTER A")); e(IntlChar::getFC_NFKC_Closure("x")); e(IntlChar::getFC_NFKC_Closure("\u{2121}"));
ini_set("intl.use_exceptions", 1);
foreach ([fn() => IntlChar::isalpha("xyz"), fn() => IntlChar::digit("z"), fn() => IntlChar::charFromName("NOPE")] as $c) { try { var_dump($c()); } catch (IntlException $x) { echo $x->getMessage(), "\n"; } }
"#);
    assert_eq!(
        out,
        "false 1 IntlChar::digit(): Invalid digit: U_ILLEGAL_ARGUMENT_ERROR\n\
         51 1 IntlChar::digit(): Invalid digit: U_ILLEGAL_ARGUMENT_ERROR\n\
         false 1 IntlChar::getPropertyName(): Failed to get property name: U_ILLEGAL_ARGUMENT_ERROR\n\
         false 1 IntlChar::getPropertyValueName(): Failed to get property name: U_ILLEGAL_ARGUMENT_ERROR\n\
         null 12 IntlChar::getPropertyValueName(): Failed to get property name: U_ILLEGAL_CHAR_FOUND\n\
         65 0 IntlChar::getPropertyValueName(): Failed to get property name: U_ZERO_ERROR\n\
         \"\" 0 IntlChar::getPropertyValueName(): Failed to get property name: U_ZERO_ERROR\n\
         \"tel\" 0 IntlChar::getPropertyValueName(): Failed to get property name: U_ZERO_ERROR\n\
         IntlChar::isalpha(): Passing a UTF-8 character for codepoint requires a string which is exactly one UTF-8 codepoint long.\n\
         IntlChar::digit(): Invalid digit\n\
         NULL\n"
    );
}

#[test]
fn intl_private_constructors_are_reflected() {
    // IntlBreakIterator, IntlCalendar, IntlTimeZone and Transliterator declare a
    // private __construct (php's stubs): visible to Reflection, not instantiable.
    let out = run(r#"
foreach (['IntlBreakIterator', 'IntlCalendar', 'IntlTimeZone', 'Transliterator'] as $c) {
  $r = new ReflectionClass($c); $m = $r->getConstructor();
  echo $c, ' ', $m->name, ' ', var_export($m->isPrivate(), true), ' ', var_export($r->isInstantiable(), true), ' ',
    count(array_filter($r->getMethods(), fn($x) => $x->name === '__construct')), "\n";
}
"#);
    assert_eq!(
        out,
        "IntlBreakIterator __construct true false 1\n\
         IntlCalendar __construct true false 1\n\
         IntlTimeZone __construct true false 1\n\
         Transliterator __construct true false 1\n"
    );
}

#[test]
fn intlcal_set_null_optional_ints() {
    // php's arginfo types the optional set() ints as plain `int`: null is
    // coerced to 0 with the deprecation, raised after set()'s own notice.
    let out = run(r#"
set_error_handler(function ($n, $m) { echo "E$n $m\n"; return true; });
$c = new IntlGregorianCalendar(); var_dump($c->set(2020, 1, null), $c->get(5), intlcal_set($c, 2020, 1, 5, null, 3));
try { $c->set(2020, 1, 5, null); } catch (Error $e) { echo $e->getMessage(), "\n"; }
"#);
    assert_eq!(
        out,
        "E8192 Calling IntlCalendar::set() with more than 2 arguments is deprecated, use either IntlCalendar::setDate() or IntlCalendar::setDateTime() instead\n\
         E8192 IntlCalendar::set(): Passing null to parameter #3 ($dayOfMonth) of type int is deprecated\n\
         E8192 Function intlcal_set() is deprecated since 8.4, use IntlCalendar::set(), IntlCalendar::setDate(), or IntlCalendar::setDateTime() instead\n\
         E8192 intlcal_set(): Passing null to parameter #5 ($hour) of type int is deprecated\n\
         bool(true)\nint(31)\nbool(true)\n\
         E8192 Calling IntlCalendar::set() with more than 2 arguments is deprecated, use either IntlCalendar::setDate() or IntlCalendar::setDateTime() instead\n\
         E8192 IntlCalendar::set(): Passing null to parameter #4 ($hour) of type int is deprecated\n\
         IntlCalendar::set() has no variant with exactly 4 parameters\n"
    );
}

#[test]
fn codepoint_iterator_next_n() {
    // CodePointBreakIterator::next(n) moves n code points at once; the last
    // code point is the one AT the new index; overshooting parks, DONE / -1.
    let out = run(r#"
$i = IntlBreakIterator::createCodePointInstance(); $i->setText("a 👍b é");
foreach ([[1],[2],[0],[-1],[9],[-9],[1]] as $a) { echo json_encode([$i->next(...$a), $i->current(), $i->getLastCodePoint()]), " "; } echo "\n";
"#);
    assert_eq!(out, "[1,1,32] [6,6,98] [6,6,98] [2,2,128077] [-1,10,-1] [-1,0,-1] [1,1,32] \n");
}

#[test]
fn grapheme_str_split_ill_formed_utf8() {
    // grapheme_str_split reads a UTF-8 UText: ill-formed bytes are kept and
    // each maximal ill-formed subpart clusters like U+FFFD.
    let out = run(r#"
foreach (["ab\xFFcd", "a\xE4\xB8b", "\xC3\u{0301}", "\xF0\x9F\x98", "\xED\xA0\x80"] as $s) echo json_encode(array_map('bin2hex', grapheme_str_split($s))), ' ';
echo json_encode(array_map('bin2hex', grapheme_str_split("ab\xFFcd", 2))), "\n";
"#);
    assert_eq!(out, r#"["61","62","ff","63","64"] ["61","e4b8","62"] ["c3cc81"] ["f09f98"] ["ed","a0","80"] ["6162","ff63","64"]"#.to_string() + "\n");
}
