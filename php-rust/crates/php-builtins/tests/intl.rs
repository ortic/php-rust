//! ext/intl (NumberFormatter / Collator / Locale over the system ICU) against
//! expectations captured from the PHP 8.5 oracle with intl on ICU 78.2. Not in
//! differential.rs: that corpus runs the oracle with `php -n`, which does not
//! load a shared intl extension.

use php_builtins::registry;
use php_runtime::run_source_with;

fn run(code: &str) -> String {
    let src = format!("<?php {code}");
    let o = run_source_with(b"intl.php", src.as_bytes(), &registry()).expect("lowers");
    assert!(o.fatal.is_none(), "fatal: {:?}", o.fatal);
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn number_formatter_styles() {
    let out = run(r#"
        $f = new NumberFormatter('en_US', NumberFormatter::DECIMAL);
        echo $f->format(1234567.891), '|', $f->format(42), '|', $f->format("12.5"), '|', $f->getPattern(), "\n";
        $f->setAttribute(NumberFormatter::FRACTION_DIGITS, 2);
        echo $f->format(3.14159), '|', $f->getPattern(), "\n";
        echo (new NumberFormatter('de_DE', NumberFormatter::PERCENT))->format(0.256), "\n";
        echo (new NumberFormatter('en_US', NumberFormatter::CURRENCY))->formatCurrency(1234.5, 'EUR'), "\n";
        $s = new NumberFormatter('en', NumberFormatter::SPELLOUT);
        echo $s->format(1234), '|';
        $s->setTextAttribute(NumberFormatter::DEFAULT_RULESET, '%spellout-ordinal');
        echo $s->format(21), '|', (new NumberFormatter('en', NumberFormatter::ORDINAL))->format(22), "\n";
        echo numfmt_create('fr_FR', NumberFormatter::DECIMAL)->format(1234.5), "\n";
    "#);
    assert_eq!(
        out,
        "1,234,567.891|42|12.5|#,##0.###\n3.14|#,##0.00\n26\u{a0}%\n€1,234.50\n\
         one thousand two hundred thirty-four|twenty-first|22nd\n1\u{202f}234,5\n"
    );
}

#[test]
fn number_formatter_errors() {
    let out = run(r#"
        $f = new NumberFormatter('en', NumberFormatter::DECIMAL);
        var_dump($f->parse("1,234.5"), $f->parse("abc"), $f->getErrorCode(), $f->getErrorMessage(), intl_get_error_message());
        var_dump(numfmt_parse($f, "abc"), intl_get_error_message());
        var_dump($f->parse("12abc", NumberFormatter::TYPE_INT64, $pos), $pos);
        var_dump($f->getAttribute(99), $f->getErrorMessage());
        try { new NumberFormatter('en', 999); } catch (IntlException $e) { echo $e->getMessage(), "\n"; }
        var_dump(numfmt_create('en', 999), intl_get_error_message(), intl_get_error_code());
        try { new NumberFormatter('xx', 1); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
        try { $f->format(1, NumberFormatter::TYPE_CURRENCY); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
        var_dump($f);
    "#);
    assert_eq!(
        out,
        "float(1234.5)\nbool(false)\nint(9)\n\
         string(62) \"NumberFormatter::parse(): Number parsing failed: U_PARSE_ERROR\"\n\
         string(12) \"U_ZERO_ERROR\"\n\
         bool(false)\nstring(52) \"numfmt_parse(): Number parsing failed: U_PARSE_ERROR\"\n\
         int(12)\nint(2)\n\
         bool(false)\nstring(83) \"NumberFormatter::getAttribute(): Error getting attribute value: U_UNSUPPORTED_ERROR\"\n\
         NumberFormatter::__construct(): number formatter creation failed\n\
         NULL\nstring(70) \"numfmt_create(): number formatter creation failed: U_UNSUPPORTED_ERROR\"\nint(16)\n\
         NumberFormatter::__construct(): Argument #1 ($locale) \"xx\" is invalid\n\
         \nDeprecated: Constant NumberFormatter::TYPE_CURRENCY is deprecated since 8.3 in intl.php on line 10\n\
         NumberFormatter::format(): Argument #2 ($type) cannot be NumberFormatter::TYPE_CURRENCY constant, use NumberFormatter::formatCurrency() method instead\n\
         object(NumberFormatter)#1 (0) {\n}\n"
    );
}

#[test]
fn collator_and_locale() {
    let out = run(r#"
        $c = new Collator('en_US');
        $a = ['b', 'a', 'B', 'é', 'e', '10', '9']; $c->sort($a); echo implode(',', $a), "\n";
        $a = ['x10', 'x9']; $c->setAttribute(Collator::NUMERIC_COLLATION, Collator::ON); $c->asort($a); echo json_encode($a), "\n";
        var_dump($c->compare('a', 'B'), $c->compare('a', "\xff"), intl_get_error_message(), bin2hex($c->getSortKey('ab')));
        try { clone $c; } catch (Error $e) { echo $e->getMessage(), "\n"; }
        echo $c->getStrength(), ' ', $c->getLocale(Locale::VALID_LOCALE), "\n";
        echo Locale::canonicalize('EN-us'), ' ', Locale::getPrimaryLanguage('de_CH'), ' ', Locale::getRegion('de_CH'), ' ', Locale::getScript('zh_Hant_TW'), "\n";
        echo Locale::getDisplayName('de_CH', 'en'), ' / ', Locale::getDisplayLanguage('fr', 'de'), "\n";
        Locale::setDefault('de_DE'); echo Locale::getDefault(), ' ', ini_get('intl.default_locale'), ' ', (new NumberFormatter('', 1))->format(1234.5), "\n";
    "#);
    assert_eq!(
        out,
        "9,10,a,b,B,e,é\n{\"1\":\"x9\",\"0\":\"x10\"}\n\
         int(-1)\nbool(false)\nstring(85) \"Collator::compare(): Error converting second argument to UTF-16: U_INVALID_CHAR_FOUND\"\n\
         string(12) \"2b2d01060106\"\n\
         Trying to clone an uncloneable object of class Collator\n2 en_US\n\
         en_US de CH Hant\nGerman (Switzerland) / Französisch\nde_DE de_DE 1.234,5\n"
    );
}

#[test]
fn transliterator_and_locale_matching() {
    let out = run(r##"
$t = Transliterator::create('Any-Latin; Latin-ASCII');
echo $t->transliterate('Привет, Ŝtüdent — 日本語 ½'), '|', $t->id, '|', transliterator_transliterate('Any-Latin; Latin-ASCII; Lower()', 'Ærøskøbing ÉCOLE'), "\n";
var_dump(Transliterator::create('Nope-Nope'), intl_get_error_message(), $t->transliterate('abc', 5), $t->getErrorMessage());
$r = Transliterator::createFromRules('a > b; c > d;'); echo $r->id, ' ', $r->transliterate('aaccx'), ' ', Transliterator::create('Latin-Cyrillic')->createInverse()->id, "\n";
var_dump(Transliterator::createFromRules('a > ;;; >> b'), intl_get_error_message());
try { $t->transliterate('abc', 2, 1); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
print_r($t); echo "\n"; var_dump((array)new Collator('en'), (array)new NumberFormatter('en', 1));
echo Locale::composeLocale(['language' => 'de', 'script' => 'Latn', 'region' => 'CH', 'variant0' => '1901', 'private0' => 'x1']), "\n";
echo json_encode([Locale::getKeywords('de_DE@currency=EUR;collation=PHONEBOOK'), Locale::getAllVariants('sl_IT_NEDIS_ROJAZ_1901'), Locale::parseLocale('sl-Latn-IT-nedis-x-prv1')]), "\n";
var_dump(Locale::acceptFromHttp('fr-CH, fr;q=0.9, en;q=0.8'), Locale::lookup(['de-DE', 'en-US', 'fr'], 'de-DE-1996-x-prv1', true, 'en'), Locale::lookup(['de_DE', 'en'], 'de-de'));
var_dump(Locale::filterMatches('de-DEVA', 'de-DE'), Locale::filterMatches('de-DE-1996', 'de-DE'), Locale::isRightToLeft('ar'));
"##);
    assert_eq!(out, r##"Privet, Student - ri ben yu  1/2|Any-Latin;Latin-ASCII|aeroskobing ecole
NULL
string(93) "Transliterator::create(): unable to open ICU transliterator with id "Nope-Nope": U_INVALID_ID"
bool(false)
string(159) "Transliterator::transliterate(): Neither "start" nor the "end" arguments can exceed the number of UTF-16 code units (in this case, 3): U_ILLEGAL_ARGUMENT_ERROR"
RulesTransPHP bbddx Cyrillic-Latin
NULL
string(166) "Transliterator::createFromRules(): unable to create ICU transliterator from rules (parse error at offset 8, after "a > ;;; ", before or at ">> b"): U_UNQUOTED_SPECIAL"
Transliterator::transliterate(): Argument #2 ($start) must be less than or equal to argument #3 ($end)
Transliterator Object
(
    [id] => Any-Latin;Latin-ASCII
)

array(0) {
}
array(0) {
}
de_Latn_CH_1901_x_x1
[{"collation":"PHONEBOOK","currency":"EUR"},["NEDIS","ROJAZ","1901"],{"language":"sl","script":"Latn","region":"IT","variant0":"NEDIS","private0":"prv1"}]
string(5) "fr_CH"
string(5) "de_de"
string(5) "de_DE"
bool(false)
bool(true)
bool(true)
"##);
}

#[test]
fn date_formatter_basics() {
    let out = run(r##"
date_default_timezone_set('Europe/Zurich');
$f = new IntlDateFormatter('en_US', IntlDateFormatter::FULL, IntlDateFormatter::FULL);
var_dump($f, $f->format(0), $f->format(1700000000.5), $f->getPattern(), $f->getTimeZoneId(), $f->getDateType(), $f->getTimeType(), $f->getCalendar(), $f->isLenient(), $f->getLocale());
$g = new IntlDateFormatter('de_DE', IntlDateFormatter::LONG, IntlDateFormatter::SHORT, 'America/New_York');
var_dump($g->format(new DateTime('2024-03-05 14:07:09', new DateTimeZone('UTC'))), $g->format(new DateTimeImmutable('@86400')));
$p = new IntlDateFormatter('fr_FR', IntlDateFormatter::NONE, IntlDateFormatter::NONE, 'UTC', IntlDateFormatter::GREGORIAN, "EEEE d MMMM y 'à' HH:mm");
var_dump($p->format(1700000000), $p->setPattern('yyyy-MM-dd'), $p->getPattern(), $p->format(1700000000), $p->parse('2023-11-14'), $p->parse('nope'), $p->getErrorCode(), $p->getErrorMessage(), intl_get_error_message());
var_dump($p->parse('2023-11-14xyz', $pos), $pos);
var_dump($p->format(['tm_sec'=>5,'tm_min'=>4,'tm_hour'=>3,'tm_mday'=>2,'tm_mon'=>0,'tm_year'=>124,'tm_wday'=>0,'tm_yday'=>0,'tm_isdst'=>0]));
var_dump(IntlDateFormatter::formatObject(new DateTime('2024-03-05 14:07:09', new DateTimeZone('Asia/Tokyo'))));
var_dump(IntlDateFormatter::formatObject(new DateTime('2024-03-05 14:07:09+02:00'), IntlDateFormatter::SHORT, 'en_GB'));
var_dump(IntlDateFormatter::formatObject(new DateTime('2024-03-05 14:07:09'), [IntlDateFormatter::MEDIUM, IntlDateFormatter::NONE], 'ja'));
var_dump(IntlDateFormatter::formatObject(new DateTimeImmutable('2024-03-05'), 'eeee, d MMM y', 'it'));
var_dump(datefmt_create('en', 99, 0), intl_get_error_message());
try { new IntlDateFormatter('en', 99, 0); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { new IntlDateFormatter('en', 0, 0, 'Nowhere/City'); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { new IntlDateFormatter('en', 0, 0, null, 7); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { $f->format('abc'); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump($f->format('abc'), intl_get_error_message());
var_dump((new IntlDateFormatter('th_TH', 1, -1, 'UTC', IntlDateFormatter::TRADITIONAL))->format(0), (new IntlDateFormatter('th_TH', 1, -1, 'UTC'))->format(0));
var_dump((new IntlDateFormatter('en', IntlDateFormatter::RELATIVE_MEDIUM, -1))->format(time()), (new IntlDateFormatter(null, null, null))->getDateType());
$c = clone $f; var_dump($c->format(0)); $f->setLenient(false); var_dump($f->isLenient(), datefmt_get_pattern($g), datefmt_format($g, 0));
var_dump($g->setTimeZone('Asia/Kolkata'), $g->getTimeZoneId(), $g->format(0));
"##);
    assert_eq!(out, r##"object(IntlDateFormatter)#1 (0) {
}
string(72) "Thursday, January 1, 1970 at 1:00:00 AM Central European Standard Time"
string(74) "Tuesday, November 14, 2023 at 11:13:20 PM Central European Standard Time"
string(37) "EEEE, MMMM d, y 'at' h:mm:ss a zzzz"
string(13) "Europe/Zurich"
int(0)
int(0)
int(1)
bool(true)
string(2) "en"
string(22) "5. März 2024 um 09:07"
string(23) "1. Januar 1970 um 19:00"
string(31) "mardi 14 novembre 2023 à 22:13"
bool(true)
string(10) "yyyy-MM-dd"
string(10) "2023-11-14"
int(1699920000)
bool(false)
int(9)
string(62) "IntlDateFormatter::parse(): Date parsing failed: U_PARSE_ERROR"
string(12) "U_ZERO_ERROR"
int(1699920000)
int(10)
string(10) "2024-01-02"
string(25) "Mar 5, 2024, 2:07:09 PM"
string(17) "05/03/2024, 14:07"
string(10) "2024/03/05"
string(20) "martedì, 5 mar 2024"
NULL
string(69) "datefmt_create(): invalid date format style: U_ILLEGAL_ARGUMENT_ERROR"
IntlException: IntlDateFormatter::__construct(): invalid date format style
IntlException: IntlDateFormatter::__construct(): No such time zone: "Nowhere/City"
IntlException: IntlDateFormatter::__construct(): Invalid value for calendar type; it must be one of IntlDateFormatter::TRADITIONAL (locale's default calendar) or IntlDateFormatter::GREGORIAN. Alternatively, it can be an IntlCalendar object
bool(false)
string(133) "IntlDateFormatter::format(): string 'abc' is not numeric, which would be required for it to be a valid date: U_ILLEGAL_ARGUMENT_ERROR"
string(25) "1 มกราคม 2513"
string(25) "1 มกราคม 1970"

Deprecated: IntlDateFormatter::__construct(): Passing null to parameter #2 ($dateType) of type int is deprecated in intl.php on line 22

Deprecated: IntlDateFormatter::__construct(): Passing null to parameter #3 ($timeType) of type int is deprecated in intl.php on line 22
string(5) "today"
int(0)
string(72) "Thursday, January 1, 1970 at 1:00:00 AM Central European Standard Time"
bool(false)
string(20) "d. MMMM y 'um' HH:mm"
string(26) "31. Dezember 1969 um 19:00"
bool(true)
string(12) "Asia/Kolkata"
string(23) "1. Januar 1970 um 05:30"
"##);
}

#[test]
fn date_formatter_edges() {
    let out = run(r##"
date_default_timezone_set('UTC');
$f = new IntlDateFormatter("en",0,0,"UTC");
var_dump($f->format(true), $f->getErrorMessage(), $f->format(null), $f->format("12.5"), $f->format(1e20), $f->format(new DateTimeZone("UTC")), $f->getErrorMessage());
$f->parse("x", $p); var_dump($p, $f->getErrorMessage());
try { datefmt_set_timezone($f, "Bad"); } catch (Throwable $e) { echo get_class($e),": ", $e->getMessage(), "\n"; }
try { datefmt_create("en",0,0,"Bad"); } catch (Throwable $e) { echo get_class($e),": ", $e->getMessage(), "\n"; }
var_dump(intl_get_error_message());
$f->setCalendar(IntlDateFormatter::TRADITIONAL); var_dump($f->getCalendar(), $f->setCalendar(5), $f->getErrorMessage());
var_dump((new IntlDateFormatter("en",0,0,new DateTimeZone("+05:30")))->getTimeZoneId());
var_dump(IntlDateFormatter::formatObject(new DateTime("2024-01-01 00:00", new DateTimeZone("America/New_York")), "zzzz", "en"));
var_dump(IntlDateFormatter::formatObject(new DateTime("2024-01-01 00:00"), IntlDateFormatter::LONG, "th_TH"));
$t = new IntlDateFormatter('th_TH', 1, -1, 'UTC', IntlDateFormatter::GREGORIAN); $t->setCalendar(0); var_dump($t->format(0), $t->getCalendar());
$t->setPattern('y'); $u = clone $t; $t->setPattern('MM'); var_dump($u->format(0), $t->format(0));
print_r($f); var_dump((array)$f, json_encode($f));
var_dump(IntlDateFormatter::create('en', 77, 0), intl_get_error_message());
try { IntlDateFormatter::formatObject(new DateTime('2024-01-01'), [1]); } catch (Throwable $e) { echo get_class($e),": ", $e->getMessage(), "\n"; }
try { IntlDateFormatter::formatObject(new DateTime('2024-01-01'), 99); } catch (Throwable $e) { echo get_class($e),": ", $e->getMessage(), "\n"; }
try { IntlDateFormatter::formatObject('x'); } catch (Throwable $e) { echo get_class($e),": ", $e->getMessage(), "\n"; }
$l = new IntlDateFormatter('de', 3, 3, 'Europe/Berlin'); var_dump($l->parse('31.12.23, 23:59'), $l->isLenient(), $l->parse('32.13.23, 25:61')); $l->setLenient(false); var_dump($l->parse('32.13.23, 25:61'));
var_dump(datefmt_format_object(new DateTimeImmutable('2020-02-29 12:00:00.123456', new DateTimeZone('Europe/Rome')), 'HH:mm:ss.SSS zzz', 'en'));
var_dump(IntlDateFormatter::formatObject(new DateTime("2024-01-01"), [1]), intl_get_error_message(), IntlDateFormatter::formatObject(new DateTime("2024-01-01"), 99), intl_get_error_message(), IntlDateFormatter::formatObject(new DateTime("2024-01-01"), [1, 99]), intl_get_error_message(), IntlDateFormatter::formatObject(new DateTime("2024-01-01"), 1.5), intl_get_error_message());
var_dump($f->format(['tm_year' => 99, 'tm_mon' => 11, 'tm_mday' => 31, 'tm_hour' => 23]), $f);
"##);
    assert_eq!(out, r##"bool(false)
string(80) "IntlDateFormatter::format(): invalid PHP type for date: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(69) "Thursday, January 1, 1970 at 12:00:12 AM Coordinated Universal Time"
string(73) "Tuesday, December 20, 5828963 at 12:00:00 AM Coordinated Universal Time"
bool(false)
string(140) "IntlDateFormatter::format(): invalid object type for date/time (only IntlCalendar and DateTimeInterface permitted): U_ILLEGAL_ARGUMENT_ERROR"
int(0)
string(62) "IntlDateFormatter::parse(): Date parsing failed: U_PARSE_ERROR"
IntlException: datefmt_set_timezone(): No such time zone: "Bad"
IntlException: datefmt_create(): No such time zone: "Bad"
string(12) "U_ZERO_ERROR"
int(0)
bool(false)
string(250) "IntlDateFormatter::setCalendar(): Invalid value for calendar type; it must be one of IntlDateFormatter::TRADITIONAL (locale's default calendar) or IntlDateFormatter::GREGORIAN. Alternatively, it can be an IntlCalendar object: U_ILLEGAL_ARGUMENT_ERROR"
string(9) "GMT+05:30"
string(21) "Eastern Standard Time"
string(101) "1 มกราคม 2024 เวลา 0 นาฬิกา 00 นาที 00 วินาที UTC"
string(25) "1 มกราคม 2513"
int(0)
string(4) "2513"
string(2) "01"
IntlDateFormatter Object
(
)
array(0) {
}
string(2) "{}"
NULL
string(80) "IntlDateFormatter::create(): invalid date format style: U_ILLEGAL_ARGUMENT_ERROR"
TypeError: IntlDateFormatter::formatObject(): Argument #1 ($datetime) must be of type object, string given
int(1704063540)
bool(true)
bool(false)
bool(false)
string(18) "12:00:00.123 GMT+1"
bool(false)
string(108) "IntlDateFormatter::formatObject(): bad format; if array, it must have two elements: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(97) "IntlDateFormatter::formatObject(): the date/time format type is invalid: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(131) "IntlDateFormatter::formatObject(): bad format; the time format (second element of the array) is not valid: U_ILLEGAL_ARGUMENT_ERROR"
string(3) "1.5"
string(131) "IntlDateFormatter::formatObject(): bad format; the time format (second element of the array) is not valid: U_ILLEGAL_ARGUMENT_ERROR"
string(69) "Friday, December 31, 1999 at 11:00:00 PM Coordinated Universal Time"
object(IntlDateFormatter)#1 (0) {
}
"##);
}

#[test]
fn intl_char() {
    let out = run(r##"
$cps = ["A", "a", "é", "ß", "ǅ", "7", "½", "٣", "(", " ", "\t", "\u{1F600}", "א", "ア", 0x378, 0xD800, 0x10FFFF, 0, 0x2028];
$ops = ['isalnum','isalpha','isbase','isblank','iscntrl','isdefined','isdigit','isgraph','isIDIgnorable','isIDPart','isIDStart','isISOControl','isJavaIDPart','isJavaIDStart','isJavaSpaceChar','islower','isMirrored','isprint','ispunct','isspace','istitle','isUAlphabetic','isULowercase','isupper','isUUppercase','isUWhiteSpace','isWhitespace','isxdigit','charDigitValue','charDirection','charType','getBlockCode','getCombiningClass','tolower','toupper','totitle','foldCase','charMirror','getBidiPairedBracket','charName','getFC_NFKC_Closure','getNumericValue','charAge','digit','ord','chr'];
foreach ($cps as $c) { $row = []; foreach ($ops as $o) { $row[] = json_encode(IntlChar::$o($c)); } echo bin2hex((string)$c), ': ', implode(' ', $row), "\n"; }
var_dump(IntlChar::hasBinaryProperty("A", IntlChar::PROPERTY_ALPHABETIC), IntlChar::getIntPropertyValue("A", IntlChar::PROPERTY_GENERAL_CATEGORY), IntlChar::digit("z", 36), IntlChar::foldCase("İ", IntlChar::FOLD_CASE_EXCLUDE_SPECIAL_I), IntlChar::charName("A", IntlChar::EXTENDED_CHAR_NAME), IntlChar::charName(0x378, IntlChar::EXTENDED_CHAR_NAME));
var_dump(IntlChar::charFromName("LATIN SMALL LETTER A"), IntlChar::charFromName("NOPE"), intl_get_error_code(), IntlChar::forDigit(11, 16), IntlChar::getIntPropertyMaxValue(IntlChar::PROPERTY_BLOCK), IntlChar::getIntPropertyMinValue(IntlChar::PROPERTY_BLOCK), IntlChar::getPropertyEnum("Alphabetic"), IntlChar::getPropertyEnum("nope"));
var_dump(IntlChar::getPropertyName(IntlChar::PROPERTY_BIDI_CLASS), IntlChar::getPropertyName(IntlChar::PROPERTY_BIDI_CLASS, IntlChar::SHORT_PROPERTY_NAME), IntlChar::getPropertyName(9999), IntlChar::getPropertyValueEnum(IntlChar::PROPERTY_BLOCK, "greek"), IntlChar::getPropertyValueName(IntlChar::PROPERTY_BLOCK, IntlChar::BLOCK_CODE_GREEK), IntlChar::getPropertyValueName(IntlChar::PROPERTY_BLOCK, 99999), IntlChar::getUnicodeVersion());
foreach (["ab", "\xff", "", 0x110000, -1, "\xc3\x28"] as $c) { var_dump(IntlChar::isalpha($c), intl_get_error_message()); }
var_dump(IntlChar::charName(0x378), intl_get_error_message(), IntlChar::toupper(0x110000));
IntlChar::enumCharNames(0x40, 0x44, function ($c, $t, $n) { echo "$c $t $n\n"; });
var_dump(IntlChar::enumCharNames("ab", 3, 'var_dump'));
$i = 0; IntlChar::enumCharTypes(function ($s, $e, $t) use (&$i) { if ($i++ < 5) echo "$s $e $t\n"; }); echo $i, "\n";
var_dump(IntlChar::NO_NUMERIC_VALUE, IntlChar::UNICODE_VERSION, IntlChar::CHAR_CATEGORY_UPPERCASE_LETTER, IntlChar::BLOCK_CODE_COUNT, count((new ReflectionClass('IntlChar'))->getConstants()));
"##);
    assert_eq!(out, r##"41: true true true false false true false true false true true false true true false false false true false false false true false true true false false true -1 0 1 1 0 "a" "A" "A" "a" "A" "A" "LATIN CAPITAL LETTER A" "" -123456789 [1,1,0,0] false 65 "A"
61: true true true false false true false true false true true false true true false true false true false false false true true false false false false true -1 0 2 1 0 "a" "A" "A" "a" "a" "a" "LATIN SMALL LETTER A" "" -123456789 [1,1,0,0] false 97 "a"
c3a9: true true true false false true false true false true true false true true false true false true false false false true true false false false false false -1 0 2 2 0 "\u00e9" "\u00c9" "\u00c9" "\u00e9" "\u00e9" "\u00e9" "LATIN SMALL LETTER E WITH ACUTE" "" -123456789 [1,1,0,0] false 233 "\u00e9"
c39f: true true true false false true false true false true true false true true false true false true false false false true true false false false false false -1 0 2 2 0 "\u00df" "\u00df" "\u00df" "\u00df" "\u00df" "\u00df" "LATIN SMALL LETTER SHARP S" "" -123456789 [1,1,0,0] false 223 "\u00df"
c785: true true true false false true false true false true true false true true false false false true false false true true false false false false false false -1 0 3 4 0 "\u01c6" "\u01c4" "\u01c5" "\u01c6" "\u01c5" "\u01c5" "LATIN CAPITAL LETTER D WITH SMALL LETTER Z WITH CARON" "" -123456789 [1,1,0,0] false 453 "\u01c5"
37: true false true false false true true true false true false false true false false false false true false false false false false false false false false true 7 2 9 1 0 "7" "7" "7" "7" "7" "7" "DIGIT SEVEN" "" 7 [1,1,0,0] 7 55 "7"
c2bd: false false true false false true false true false false false false false false false false false true false false false false false false false false false false -1 10 11 2 0 "\u00bd" "\u00bd" "\u00bd" "\u00bd" "\u00bd" "\u00bd" "VULGAR FRACTION ONE HALF" "" 0.5 [1,1,0,0] false 189 "\u00bd"
d9a3: true false true false false true true true false true false false true false false false false true false false false false false false false false false true 3 5 9 12 0 "\u0663" "\u0663" "\u0663" "\u0663" "\u0663" "\u0663" "ARABIC-INDIC DIGIT THREE" "" 3 [1,1,0,0] 3 1635 "\u0663"
28: false false false false false true false true false false false false false false false false true true true false false false false false false false false false -1 10 20 1 0 "(" "(" "(" "(" ")" ")" "LEFT PARENTHESIS" "" -123456789 [1,1,0,0] false 40 "("
20: false false false true false true false false false false false false false false true false false true false true false false false false false true true false -1 9 12 1 0 " " " " " " " " " " " " "SPACE" "" -123456789 [1,1,0,0] false 32 " "
09: false false false true true true false false false false false true false false false false false false false true false false false false false true true false -1 8 15 1 0 "\t" "\t" "\t" "\t" "\t" "\t" "" "" -123456789 [1,1,0,0] false 9 "\t"
f09f9880: false false false false false true false true false false false false false false false false false true false false false false false false false false false false -1 10 27 206 0 "\ud83d\ude00" "\ud83d\ude00" "\ud83d\ude00" "\ud83d\ude00" "\ud83d\ude00" "\ud83d\ude00" "GRINNING FACE" "" -123456789 [6,1,0,0] false 128512 "\ud83d\ude00"
d790: true true true false false true false true false true true false true true false false false true false false false true false false false false false false -1 1 5 11 0 "\u05d0" "\u05d0" "\u05d0" "\u05d0" "\u05d0" "\u05d0" "HEBREW LETTER ALEF" "" -123456789 [1,1,0,0] false 1488 "\u05d0"
e382a2: true true true false false true false true false true true false true true false false false true false false false true false false false false false false -1 0 5 63 0 "\u30a2" "\u30a2" "\u30a2" "\u30a2" "\u30a2" "\u30a2" "KATAKANA LETTER A" "" -123456789 [1,1,0,0] false 12450 "\u30a2"
383838: false false false false false false false false false false false false false false false false false false false false false false false false false false false false -1 0 0 8 0 888 888 888 888 888 888 "" "" -123456789 [0,0,0,0] false 888 "\u0378"
3535323936: false false false false false true false false false false false false false false false false false false false false false false false false false false false false -1 0 18 75 0 55296 55296 55296 55296 55296 55296 "" "" -123456789 [2,0,0,0] false 55296 
31313134313131: false false false false false false false false false false false false false false false false false false false false false false false false false false false false -1 18 0 110 0 1114111 1114111 1114111 1114111 1114111 1114111 "" "" -123456789 [2,0,0,0] false 1114111 "\udbff\udfff"
30: false false false false true true false false true false false true true false false false false false false false false false false false false false false false -1 18 15 1 0 0 0 0 0 0 0 "" "" -123456789 [1,1,0,0] false 0 "\u0000"
38323332: false false false false true true false false false false false false false false true false false true false true false false false false false true true false -1 9 13 40 0 8232 8232 8232 8232 8232 8232 "LINE SEPARATOR" "" -123456789 [1,1,0,0] false 8232 "\u2028"
bool(true)
int(1)
int(35)
string(1) "i"
string(22) "LATIN CAPITAL LETTER A"
string(17) "<unassigned-0378>"
int(97)
NULL
int(12)
int(98)
int(346)
int(0)
int(0)
int(-1)
string(10) "Bidi_Class"
string(2) "bc"
bool(false)
int(8)
string(16) "Greek_And_Coptic"
bool(false)
array(4) {
  [0]=>
  int(17)
  [1]=>
  int(0)
  [2]=>
  int(0)
  [3]=>
  int(0)
}
NULL
string(147) "IntlChar::isalpha(): Passing a UTF-8 character for codepoint requires a string which is exactly one UTF-8 codepoint long.: U_ILLEGAL_ARGUMENT_ERROR"
NULL
string(69) "IntlChar::isalpha(): Codepoint out of range: U_ILLEGAL_ARGUMENT_ERROR"
NULL
string(147) "IntlChar::isalpha(): Passing a UTF-8 character for codepoint requires a string which is exactly one UTF-8 codepoint long.: U_ILLEGAL_ARGUMENT_ERROR"
NULL
string(69) "IntlChar::isalpha(): Codepoint out of range: U_ILLEGAL_ARGUMENT_ERROR"
NULL
string(69) "IntlChar::isalpha(): Codepoint out of range: U_ILLEGAL_ARGUMENT_ERROR"
NULL
string(147) "IntlChar::isalpha(): Passing a UTF-8 character for codepoint requires a string which is exactly one UTF-8 codepoint long.: U_ILLEGAL_ARGUMENT_ERROR"
string(0) ""
string(147) "IntlChar::isalpha(): Passing a UTF-8 character for codepoint requires a string which is exactly one UTF-8 codepoint long.: U_ILLEGAL_ARGUMENT_ERROR"
NULL
64 0 COMMERCIAL AT
65 0 LATIN CAPITAL LETTER A
66 0 LATIN CAPITAL LETTER B
67 0 LATIN CAPITAL LETTER C
bool(false)
0 32 15
32 33 12
33 36 23
36 37 25
37 40 23
4144
float(-123456789)
string(4) "17.0"
int(1)
int(347)
int(666)
"##);
}

#[test]
fn grapheme_extract() {
    let out = run(r##"
$s = "ae\u{0301}x\u{1F468}\u{200D}\u{1F469}z";
foreach ([[2, 0, 0], [3, 1, 0], [4, 2, 0], [1, 0, 1], [2, 0, 3], [10, 0, 0], [2, 1, 4], [2, 2, 3], [1, 0, 2], [0, 0, 0], [5, 1, 1]] as [$n, $t, $o]) {
  $next = null; $r = grapheme_extract($s, $n, $t, $o, $next); var_dump($r === false ? false : bin2hex($r), $next);
}
var_dump(grapheme_extract("abc", 2), grapheme_extract("abc", 1, GRAPHEME_EXTR_COUNT, -1, $nx), $nx, bin2hex(grapheme_extract("a\xffb", 3, 0, 0, $nx)), $nx, grapheme_extract("", 1));
foreach ([[-1, 0, 0], [1, 9, 0], [1, 0, 5], [1, 0, -9], [1, 0, 3]] as [$n, $t, $o]) { try { var_dump(grapheme_extract("abc", $n, $t, $o)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; } }
var_dump(grapheme_extract("abc", 1, 0, 5), intl_get_error_message(), grapheme_extract("", 1), intl_get_error_message(), grapheme_extract("e\u{301}\u{301}\u{301}", 2, 1), grapheme_extract("\xff\u{301}b", 1));
var_dump(grapheme_extract("a\x80\x80", 1, 0, 1), intl_get_error_message(), grapheme_extract("\xc0a", 1), grapheme_extract("\xf5\xffz", 1));
"##);
    assert_eq!(out, r##"string(8) "6165cc81"
int(4)
string(2) "61"
int(1)
string(10) "6165cc8178"
int(5)
string(6) "65cc81"
int(4)
string(24) "78f09f91a8e2808df09f91a9"
int(16)
string(34) "6165cc8178f09f91a8e2808df09f91a97a"
int(17)
string(2) "78"
int(5)
string(2) "78"
int(5)
string(4) "cc81"
int(4)
string(0) ""
int(0)
string(8) "65cc8178"
int(5)
string(2) "ab"
string(1) "c"
int(3)
string(6) "61ff62"
int(3)
bool(false)
ValueError: grapheme_extract(): Argument #2 ($size) must be greater than or equal to 0
ValueError: grapheme_extract(): Argument #3 ($type) must be one of GRAPHEME_EXTR_COUNT, GRAPHEME_EXTR_MAXBYTES, or GRAPHEME_EXTR_MAXCHARS
bool(false)
bool(false)
bool(false)
bool(false)
string(75) "grapheme_extract(): start not contained in string: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(75) "grapheme_extract(): start not contained in string: U_ILLEGAL_ARGUMENT_ERROR"
string(0) ""
string(2) "́"
bool(false)
string(84) "grapheme_extract(): grapheme_extract: invalid input string: U_ILLEGAL_ARGUMENT_ERROR"
string(1) "a"
string(1) "z"
"##);
}

#[test]
fn spoofchecker() {
    let out = run(r##"
$s = new Spoofchecker();
var_dump($s, $s->isSuspicious('paypal'), $s->isSuspicious("pаypal"), $s->isSuspicious("pаypal", $e), $e, $s->areConfusable('google', 'goog1e'), $s->areConfusable('paypal', "pаypal", $e2), $e2, $s->areConfusable('abc', 'xyz'));
$s->setChecks(Spoofchecker::MIXED_SCRIPT_CONFUSABLE); var_dump($s->isSuspicious("pаypal", $e), $e);
$s->setAllowedLocales('en_US'); var_dump($s->isSuspicious("Привет", $e), $e);
$s->setRestrictionLevel(Spoofchecker::HIGHLY_RESTRICTIVE); $s->setChecks(16); var_dump($s->isSuspicious("abcПривет", $e), $e);
try { $s->setRestrictionLevel(5); } catch (Throwable $x) { echo get_class($x), ': ', $x->getMessage(), "\n"; }
var_dump($s->isSuspicious("\xff", $e), $e, $s->areConfusable("\xff", "a"));
$t = new Spoofchecker(); var_dump($t->isSuspicious("user@exаmple.com"), $t->isSuspicious("hello@example.com"));
$t->setAllowedChars('[a-z]'); var_dump($t->isSuspicious("abc"), $t->isSuspicious("abcé"));
try { $t->setAllowedChars('[a-z', 0); } catch (Throwable $x) { echo get_class($x), ': ', $x->getMessage(), "\n"; }
try { clone $t; echo "cloned\n"; } catch (Throwable $x) { echo get_class($x), ': ', $x->getMessage(), "\n"; }
print_r($t); var_dump((array)$t);
try { (new Spoofchecker)->setAllowedChars('[a-z]', 99); } catch (Throwable $x) { echo get_class($x), ': ', $x->getMessage(), "\n"; }
$u = new Spoofchecker(); $u->setAllowedChars('[A-Z]', Spoofchecker::IGNORE_SPACE | Spoofchecker::CASE_INSENSITIVE); var_dump($u->isSuspicious('abc'));
$u->setChecks(0); var_dump($u->isSuspicious('abc', $e), $e); $u->setAllowedLocales('xx-bogus,,'); var_dump($u->isSuspicious('Ж'));
"##);
    assert_eq!(out, r##"object(Spoofchecker)#1 (0) {
}
bool(false)
bool(true)
bool(true)
int(16)
bool(true)
bool(true)
int(2)
bool(false)
bool(false)
int(0)
bool(true)
int(64)
bool(true)
int(16)
ValueError: Spoofchecker::setRestrictionLevel(): Argument #1 ($level) must be one of Spoofchecker::ASCII, Spoofchecker::SINGLE_SCRIPT_RESTRICTIVE, Spoofchecker::HIGHLY_RESTRICTIVE, Spoofchecker::MODERATELY_RESTRICTIVE, Spoofchecker::MINIMALLY_RESTRICTIVE, or Spoofchecker::UNRESTRICTIVE

Warning: Spoofchecker::areConfusable(): (27) U_INVALID_STATE_ERROR in intl.php on line 8
bool(false)
int(0)
bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
ValueError: Spoofchecker::setAllowedChars(): Argument #1 ($pattern) must be a valid regular expression character set pattern
cloned
Spoofchecker Object
(
)
array(0) {
}
ValueError: Spoofchecker::setAllowedChars(): Argument #2 ($patternOptions) must be a valid pattern option, 0 or (SpoofChecker::IGNORE_SPACE|(<none> or SpoofChecker::USET_CASE_INSENSITIVE or SpoofChecker::USET_ADD_CASE_MAPPINGS or SpoofChecker::USET_SIMPLE_CASE_INSENSITIVE))
bool(false)
bool(false)
int(0)
bool(true)
"##);
}

#[test]
fn message_formatter() {
    let out = run(r##"
date_default_timezone_set('Europe/Zurich');
$m = new MessageFormatter('en_US', '{0} has {1, number} files, {2, number, integer} new; {3}');
var_dump($m, $m->format([ 'Ann', 1234.5, 3.7, 1234.5 ]), $m->getPattern(), $m->getLocale());
var_dump(MessageFormatter::formatMessage('en', '{n, plural, =0{none} one{# file} other{# files}} for {who}', ['n' => 3, 'who' => 'Bob']));
var_dump(msgfmt_format_message('de', '{g, select, female{sie} male{er} other{es}} am {d, date, long} um {d, time, short}', ['g' => 'female', 'd' => 0]));
var_dump(msgfmt_format_message('en', '{0, selectordinal, one{#st} two{#nd} few{#rd} other{#th}} {1, spellout} {2, number, percent} {3, number, currency}', [22, 42, 0.25, 9.5]));
var_dump(msgfmt_format_message('fr', "It''s '{'quoted'}' {0}", [true]), msgfmt_format_message('en', '{0} {1} {2}', [null, 3, 'z']));
var_dump(msgfmt_format_message('en', '{0, date}', [new DateTime('2024-03-05 14:00', new DateTimeZone('UTC'))]), msgfmt_format_message('en', '{0, number}', ['12abc']));
var_dump(msgfmt_format_message('en', '{0} {x}', [1, 'x' => 2]), intl_get_error_message());
var_dump(msgfmt_format_message('en', '{0', [1]), intl_get_error_message());
try { new MessageFormatter('en', '{0'); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump(MessageFormatter::create('en', '{0'), intl_get_error_message());
var_dump($m->format(['a']), $m->getErrorMessage());
var_dump($m->format([[1]]), $m->getErrorMessage());
$p = new MessageFormatter('en', '{0} is {1, number} at {2, number, integer}'); var_dump($p->parse('x is 1,234.5 at 7'), $p->parse('nope'), $p->getErrorMessage(), msgfmt_parse_message('en', '{0, date, short}', '3/5/24'));
var_dump($p->setPattern('{a} & {b}'), $p->getPattern(), $p->format(['a' => 1, 'b' => 2.5]), $p->format(['b' => 'B']), $p->setPattern('{'), $p->getErrorMessage());
$c = clone $p; var_dump($c->format(['a' => 'x', 'b' => 'y']));
"##);
    assert_eq!(out, r##"object(MessageFormatter)#1 (0) {
}
string(36) "Ann has 1,234.5 files, 3 new; 1234.5"
string(56) "{0} has {1, number} files, {2, number, integer} new; {3}"
string(5) "en_US"
string(15) "3 files for Bob"
string(30) "sie am 1. Januar 1970 um 01:00"
string(25) "22nd forty-two 25% ¤9.50"
string(15) "It's {quoted} 1"
string(4) " 3 z"
string(11) "Mar 5, 2024"
string(2) "12"
string(3) "1 2"
string(12) "U_ZERO_ERROR"
bool(false)
string(72) "msgfmt_format_message(): Creating message formatter failed: U_ZERO_ERROR"
IntlException: MessageFormatter::__construct(): message formatter creation failed
NULL
string(81) "MessageFormatter::create(): message formatter creation failed: U_UNMATCHED_BRACES"
string(29) "a has {1} files, {2} new; {3}"
string(12) "U_ZERO_ERROR"

Warning: Array to string conversion in intl.php on line 15
string(33) "Array has {1} files, {2} new; {3}"
string(12) "U_ZERO_ERROR"
array(3) {
  [0]=>
  string(1) "x"
  [1]=>
  float(1234.5)
  [2]=>
  int(7)
}
bool(false)
string(64) "MessageFormatter::parse(): Parsing failed: U_MESSAGE_PARSE_ERROR"
array(1) {
  [0]=>
  float(1709596800)
}
bool(true)
string(9) "{a} & {b}"
string(7) "1 & 2.5"
string(7) "{a} & B"
bool(false)
string(98) "MessageFormatter::setPattern(): Error setting symbol value at line 0, offset 0: U_UNMATCHED_BRACES"
string(4) "{}{}"
"##);
}

#[test]
fn message_formatter_quirks() {
    let out = run(r##"
date_default_timezone_set('Europe/Zurich');
var_dump(msgfmt_format_message("en", "{x, number, integer}", ['x' => PHP_INT_MAX]), intl_get_error_message(), msgfmt_format_message("en", "{0, number, integer}", [PHP_INT_MAX]), intl_get_error_message());
var_dump(msgfmt_format_message("en", "{x, number, integer} {y, number, integer}", ['x' => 3.9, 'y' => "7"]));
numfmt_create('en', 999); var_dump(intl_get_error_code(), msgfmt_format_message('en', '{0', [1]), intl_get_error_code(), intl_get_error_message());
foreach (['{0,foo}', '{0, number, #.#.#}', "{0, plural, one{x}}", "{a} {a, number}", ''] as $pat) {
  var_dump(msgfmt_create('en', $pat), intl_get_error_code(), intl_get_error_message());
  try { new MessageFormatter('en', $pat); echo "ok\n"; } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
var_dump(msgfmt_format_message('en', '{a} {b}', ['a' => [1], 'b' => 2]), intl_get_error_message());
var_dump(msgfmt_format_message('en', '{a}', ['a' => 1, 'zz' => [1]]), intl_get_error_message());
$m = new MessageFormatter('en', '{0} {1, number}'); var_dump($m->format(['x', 'y' => 3]), $m->format([1 => 2.5, 0 => 'a']));
var_dump(MessageFormatter::parseMessage('en', '{a} {b, number}', 'x 5'), intl_get_error_message());
var_dump(msgfmt_format_message('xx', '{0}', [1]), msgfmt_format_message('', '{0, number}', [1234.5]));
var_dump(msgfmt_format_message('en', '{0, time, short} {0, date, ::yMMMd}', [new DateTimeImmutable('2024-01-02 03:04', new DateTimeZone('Asia/Tokyo'))]));
var_dump(msgfmt_format_message('en', '{0,number,integer}', ['abc']), msgfmt_format_message('en', '{0,number}', [true]), msgfmt_format_message('en', '{0,number}', [null]), intl_get_error_message());
"##);
    assert_eq!(out, r##"string(25) "9,223,372,036,854,776,000"
string(12) "U_ZERO_ERROR"
bool(false)
string(126) "msgfmt_format_message(): Found PHP integer with absolute value too large for 32 bit integer argument: U_ILLEGAL_ARGUMENT_ERROR"
string(3) "4 7"
int(16)
bool(false)
int(16)
string(79) "msgfmt_format_message(): Creating message formatter failed: U_UNSUPPORTED_ERROR"
NULL
int(1)
string(76) "msgfmt_create(): message formatter creation failed: U_ILLEGAL_ARGUMENT_ERROR"
IntlException: MessageFormatter::__construct(): message formatter creation failed
NULL
int(65555)
string(70) "msgfmt_create(): message formatter creation failed: U_UNQUOTED_SPECIAL"
IntlException: MessageFormatter::__construct(): message formatter creation failed
NULL
int(65807)
string(77) "msgfmt_create(): message formatter creation failed: U_DEFAULT_KEYWORD_MISSING"
IntlException: MessageFormatter::__construct(): message formatter creation failed
object(MessageFormatter)#3 (0) {
}
int(-127)
string(23) "U_USING_DEFAULT_WARNING"
ok
NULL
int(1)
string(76) "msgfmt_create(): message formatter creation failed: U_ILLEGAL_ARGUMENT_ERROR"
IntlException: MessageFormatter::__construct(): message formatter creation failed

Warning: Array to string conversion in intl.php on line 10
string(7) "Array 2"
string(80) "MessageFormatter::__construct(): message formatter creation failed: U_ZERO_ERROR"
bool(false)
string(133) "msgfmt_format_message(): No strategy to convert the value given for the argument with key 'zz' is available: U_ILLEGAL_ARGUMENT_ERROR"
string(5) "x {1}"
string(5) "a 2.5"
bool(false)
string(74) "MessageFormatter::parseMessage(): Parsing failed: U_ARGUMENT_TYPE_MISMATCH"
string(1) "1"
string(6) "1234.5"
string(21) "7:04 PM Jan 1, 2024"
string(1) "0"
string(1) "1"
string(1) "0"
string(62) "MessageFormatter::parseMessage(): Parsing failed: U_ZERO_ERROR"
"##);
}

#[test]
fn break_iterators() {
    let out = run(r##"
$t = "Héllo wörld, it's 3.5 o'clock! Ünïcode 😀 ok.";
foreach (['createWordInstance', 'createCharacterInstance', 'createLineInstance', 'createSentenceInstance', 'createCodePointInstance'] as $c) {
  $b = $c === 'createCodePointInstance' ? IntlBreakIterator::$c() : IntlBreakIterator::$c('en'); var_dump(get_class($b)); $b->setText($t);
  echo json_encode(iterator_to_array($b)), "\n";
  echo json_encode([$b->first(), $b->next(), $b->next(2), $b->current(), $b->last(), $b->previous(), $b->following(7), $b->preceding(7), $b->isBoundary(6), $b->isBoundary(2), $b->preceding(0), $b->following(999)]), "\n";
}
$w = IntlBreakIterator::createWordInstance(''); $w->setText($t);
$s = []; foreach ($w as $k => $pos) { $s[] = [$k, $pos, $w->getRuleStatus()]; } echo json_encode($s), "\n";
echo json_encode(iterator_to_array($w->getPartsIterator())), "\n";
echo json_encode(iterator_to_array($w->getPartsIterator(IntlPartsIterator::KEY_LEFT))), json_encode(iterator_to_array($w->getPartsIterator(IntlPartsIterator::KEY_RIGHT))), "\n";
var_dump($w->getText(), $w->getLocale(Locale::VALID_LOCALE), $w->getErrorCode(), $w->getErrorMessage(), $w, IntlBreakIterator::DONE, IntlBreakIterator::WORD_LETTER);
$e = IntlBreakIterator::createWordInstance('en'); var_dump($e->getText(), $e->first(), $e->current(), $e->next(), $e->following(3), intl_get_error_message());
try { $w->following(-1); } catch (Throwable $x) { echo get_class($x), ': ', $x->getMessage(), "\n"; } var_dump(intl_get_error_message());
$r = new IntlRuleBasedBreakIterator('$a=[a-z]; $a+;'); $r->setText('ab cd'); echo json_encode(iterator_to_array($r)), json_encode($r->getRuleStatusVec()), "\n"; var_dump(strlen($r->getRules()) > 0);
try { new IntlRuleBasedBreakIterator('[['); } catch (Throwable $x) { echo get_class($x), ': ', $x->getMessage(), "\n"; }
$c = IntlBreakIterator::createCodePointInstance(); $c->setText("a😀b"); $c->next(); $c->next(); var_dump($c->getLastCodePoint());
$cl = clone $w; var_dump($cl->current(), $cl->getText() === $w->getText());
var_dump($w->setText("\xff"), $w->getErrorMessage(), IntlBreakIterator::createWordInstance('xx') !== null);
try { new IntlBreakIterator(); } catch (Throwable $x) { echo get_class($x), ': ', $x->getMessage(), "\n"; }
var_dump((array)$w, json_encode($w));
"##);
    assert_eq!(out, r##"string(26) "IntlRuleBasedBreakIterator"
[0,6,7,13,14,15,19,20,23,24,31,32,33,42,43,47,48,50,51]
[0,6,13,13,51,50,13,6,true,false,-1,-1]
string(26) "IntlRuleBasedBreakIterator"
[0,1,3,4,5,6,7,8,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,35,36,38,39,40,41,42,43,47,48,49,50,51]
[0,1,4,4,51,50,8,6,true,false,-1,-1]
string(26) "IntlRuleBasedBreakIterator"
[0,7,15,20,24,33,43,48,51]
[0,7,20,20,51,48,15,0,false,false,-1,-1]
string(26) "IntlRuleBasedBreakIterator"
[0,33,51]
[0,33,-1,51,51,33,33,0,false,false,-1,-1]
string(26) "IntlCodePointBreakIterator"
[0,1,3,4,5,6,7,8,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,35,36,38,39,40,41,42,43,47,48,49,50,51]
[0,1,4,4,51,50,8,6,true,false,-1,-1]
[[0,0,0],[1,6,200],[2,7,0],[3,13,200],[4,14,0],[5,15,0],[6,19,200],[7,20,0],[8,23,100],[9,24,0],[10,31,200],[11,32,0],[12,33,0],[13,42,200],[14,43,0],[15,47,0],[16,48,0],[17,50,200],[18,51,0]]
["H\u00e9llo"," ","w\u00f6rld",","," ","it's"," ","3.5"," ","o'clock","!"," ","\u00dcn\u00efcode"," ","\ud83d\ude00"," ","ok","."]
{"0":"H\u00e9llo","6":" ","7":"w\u00f6rld","13":",","14":" ","15":"it's","19":" ","20":"3.5","23":" ","24":"o'clock","31":"!","32":" ","33":"\u00dcn\u00efcode","42":" ","43":"\ud83d\ude00","47":" ","48":"ok","50":"."}{"6":"H\u00e9llo","7":" ","13":"w\u00f6rld","14":",","15":" ","19":"it's","20":" ","23":"3.5","24":" ","31":"o'clock","32":"!","33":" ","42":"\u00dcn\u00efcode","43":" ","47":"\ud83d\ude00","48":" ","50":"ok","51":"."}
string(51) "Héllo wörld, it's 3.5 o'clock! Ünïcode 😀 ok."
string(0) ""
int(0)
string(12) "U_ZERO_ERROR"
object(IntlRuleBasedBreakIterator)#2 (3) {
  ["valid"]=>
  bool(true)
  ["text"]=>
  string(51) "Héllo wörld, it's 3.5 o'clock! Ünïcode 😀 ok."
  ["type"]=>
  string(33) "N6icu_7822RuleBasedBreakIteratorE"
}
int(-1)
int(200)
NULL
int(0)
int(0)
int(-1)
int(-1)
string(12) "U_ZERO_ERROR"
string(12) "U_ZERO_ERROR"
[0,2,3,5][0]
bool(true)
IntlException: IntlRuleBasedBreakIterator::__construct(): unable to create RuleBasedBreakIterator from rules (parse error on line 1, offset 1)
int(128512)
int(0)
bool(true)
bool(true)
string(12) "U_ZERO_ERROR"
bool(true)
Error: Call to private IntlBreakIterator::__construct() from global scope
array(0) {
}
string(2) "{}"
"##);
}

#[test]
fn break_iterator_prompts() {
    let out = run(r##"
// Laravel\Prompts\Concerns\TypedValue::findPreviousWordStart's intl branch
foreach (["hello world", "héllo wörld ", "foo-bar_baz.qux", "日本語のテキスト", "a  b", "", "x😀y z", "end."] as $before) {
    $iterator = IntlBreakIterator::createWordInstance('');
    $iterator->setText($before);
    $wordStartByte = $iterator->preceding(strlen($before));
    echo json_encode([$before, $wordStartByte, $wordStartByte === IntlBreakIterator::DONE ? null : mb_strlen(substr($before, 0, $wordStartByte), 'UTF-8')], JSON_UNESCAPED_UNICODE), "\n";
}
foreach (['ja', 'th', 'zh'] as $l) { $b = IntlBreakIterator::createWordInstance($l); $b->setText('日本語のテキストนี่คือภาษาไทย'); echo json_encode(iterator_to_array($b)), "\n"; }
$l = IntlBreakIterator::createLineInstance('en'); $l->setText("A long line\nwith a hard break and soft-hyphen-words."); foreach ($l as $p) { echo $p, ':', $l->getRuleStatus(), ' '; } echo "\n";
var_dump(IntlBreakIterator::createTitleInstance('en'));
"##);
    assert_eq!(out, r##"["hello world",6,6]
["héllo wörld ",13,11]
["foo-bar_baz.qux",4,4]
["日本語のテキスト",12,4]
["a  b",3,3]
["",-1,null]
["x😀y z",7,4]
["end.",3,3]
[0,9,12,24,33,42,54,63]
[0,9,12,24,33,42,54,63]
[0,9,12,24,33,42,54,63]
0:0 2:0 7:0 12:100 17:0 19:0 24:0 30:0 34:0 39:0 46:0 52:0 
object(IntlRuleBasedBreakIterator)#4 (3) {
  ["valid"]=>
  bool(true)
  ["text"]=>
  NULL
  ["type"]=>
  string(33) "N6icu_7822RuleBasedBreakIteratorE"
}
"##);
}

#[test]
fn intl_time_zone() {
    let out = run(r##"
date_default_timezone_set('Europe/Zurich');
$z = IntlTimeZone::createTimeZone('America/New_York');
var_dump($z->getID(), $z->getRawOffset(), $z->getDSTSavings(), $z->useDaylightTime(), $z->getDisplayName(), $z->getDisplayName(true, IntlTimeZone::DISPLAY_SHORT, 'de'), $z->getDisplayName(false, IntlTimeZone::DISPLAY_LONG_GMT, 'fr'));
var_dump($z->getOffset(1700000000000.0, false, $raw, $dst), $raw, $dst, $z->getOffset(1690000000000.0, true, $raw, $dst), $raw, $dst);
var_dump(IntlTimeZone::createTimeZone('Nope/Zone')->getID(), IntlTimeZone::getGMT()->getID(), IntlTimeZone::getUnknown()->getID());
var_dump(IntlTimeZone::countEquivalentIDs('Europe/Zurich'), IntlTimeZone::getEquivalentID('Europe/Zurich', 0), IntlTimeZone::getCanonicalID('Asia/Calcutta', $sys), $sys, IntlTimeZone::getCanonicalID('GMT+05:30', $sys), $sys, IntlTimeZone::getCanonicalID('Nope'), intl_get_error_message());
var_dump(IntlTimeZone::getRegion('Europe/Zurich'), IntlTimeZone::getRegion('Nope'), IntlTimeZone::getIanaID('Asia/Calcutta'), IntlTimeZone::getWindowsID('Europe/Zurich'), IntlTimeZone::getIDForWindowsID('W. Europe Standard Time'), IntlTimeZone::getIDForWindowsID('W. Europe Standard Time', 'CH'), IntlTimeZone::getWindowsID('Nope'), intl_get_error_message());
var_dump(IntlTimeZone::getTZDataVersion() !== '', $z->hasSameRules(IntlTimeZone::createTimeZone('US/Eastern')), $z->hasSameRules(IntlTimeZone::getGMT()));
$e = IntlTimeZone::createEnumeration('CH'); var_dump(get_class($e), iterator_to_array($e));
var_dump(count(iterator_to_array(IntlTimeZone::createEnumeration())) > 400, iterator_to_array(IntlTimeZone::createEnumeration(19800000)), iterator_to_array(IntlTimeZone::createTimeZoneIDEnumeration(IntlTimeZone::TYPE_CANONICAL_LOCATION, 'LI')), iterator_to_array(IntlTimeZone::createTimeZoneIDEnumeration(IntlTimeZone::TYPE_CANONICAL, null, 20700000)));
var_dump($z->toDateTimeZone()->getName(), IntlTimeZone::createTimeZone('GMT+05:30')->toDateTimeZone()->getName(), IntlTimeZone::fromDateTimeZone(new DateTimeZone('+02:00'))->getID(), IntlTimeZone::fromDateTimeZone(new DateTimeZone('Asia/Tokyo'))->getID());
var_dump(intltz_get_raw_offset($z), intltz_get_id(intltz_create_time_zone('UTC')), $z->getErrorCode(), $z->getErrorMessage());
try { new IntlTimeZone(); } catch (Throwable $x) { echo get_class($x), ': ', $x->getMessage(), "\n"; }
var_dump($z->getDisplayName(false, 99), intl_get_error_message());
try { IntlTimeZone::getUnknown()->toDateTimeZone(); } catch (Throwable $x) { echo get_class($x), ": ", $x->getMessage(), " <- ", get_class($x->getPrevious()), "\n"; }
$c = clone $z; var_dump($c->getID(), $c == $z, IntlTimeZone::createTimeZone('UTC') == IntlTimeZone::getGMT(), IntlTimeZone::createTimeZone('Etc/UTC') == IntlTimeZone::createTimeZone('Etc/UTC'));
print_r(IntlTimeZone::createTimeZone("Asia/Tokyo")); echo "\n"; var_dump((array)$z);
$z = IntlTimeZone::createTimeZone('America/New_York'); $c = clone $z; var_dump($c == $z, IntlTimeZone::createTimeZone('UTC') == IntlTimeZone::createTimeZone('UTC'));
$n = new NumberFormatter('en', 1); $m = clone $n; var_dump($n == $m);
var_dump(new NumberFormatter("en", 1) == new NumberFormatter("de", 2), IntlTimeZone::createTimeZone("UTC") <=> IntlTimeZone::getGMT());
"##);
    assert_eq!(out, r##"string(16) "America/New_York"
int(-18000000)
int(3600000)
bool(true)
string(21) "Eastern Standard Time"
string(5) "GMT-4"
string(11) "UTC−05:00"
bool(true)
int(-18000000)
int(0)
bool(true)
int(-18000000)
int(3600000)
string(11) "Etc/Unknown"
string(3) "GMT"
string(11) "Etc/Unknown"
int(3)
string(15) "Europe/Busingen"
string(13) "Asia/Calcutta"
bool(true)
string(9) "GMT+05:30"
bool(false)
bool(false)
string(86) "IntlTimeZone::getCanonicalID(): error obtaining canonical ID: U_ILLEGAL_ARGUMENT_ERROR"
string(2) "CH"
bool(false)
string(12) "Asia/Kolkata"
string(23) "W. Europe Standard Time"
string(13) "Europe/Berlin"
string(13) "Europe/Zurich"
bool(false)
string(79) "IntlTimeZone::getWindowsID(): unknown system timezone: U_ILLEGAL_ARGUMENT_ERROR"
bool(true)
bool(true)
bool(false)
string(12) "IntlIterator"
array(1) {
  [0]=>
  string(13) "Europe/Zurich"
}
bool(true)
array(4) {
  [0]=>
  string(13) "Asia/Calcutta"
  [1]=>
  string(12) "Asia/Colombo"
  [2]=>
  string(12) "Asia/Kolkata"
  [3]=>
  string(3) "IST"
}
array(1) {
  [0]=>
  string(12) "Europe/Vaduz"
}
array(1) {
  [0]=>
  string(13) "Asia/Katmandu"
}
string(16) "America/New_York"
string(6) "+05:30"
string(9) "GMT+02:00"
string(10) "Asia/Tokyo"
int(-18000000)
string(3) "UTC"
int(0)
string(12) "U_ZERO_ERROR"
Error: Call to private IntlTimeZone::__construct() from global scope
bool(false)
string(76) "IntlTimeZone::getDisplayName(): wrong display type: U_ILLEGAL_ARGUMENT_ERROR"
IntlException: DateTimeZone constructor threw exception <- DateInvalidTimeZoneException
string(16) "America/New_York"
bool(true)
bool(false)
bool(true)
IntlTimeZone Object
(
    [valid] => 1
    [id] => Asia/Tokyo
    [rawOffset] => 32400000
    [currentOffset] => 32400000
)

array(0) {
}
bool(true)
bool(true)
bool(true)
bool(true)
int(1)
"##);
}

#[test]
fn print_r_debug_info() {
    let out = run(r##"
date_default_timezone_set('UTC');
class U { private $a = 1; protected $b = 2; public $c = 3; public function __debugInfo() { return ['x' => $this->a, "\0U\0p" => 5, "\0*\0q" => [1, 2], 7 => null]; } }
class V { private $a = 1; protected $b = [2]; public $c; }
print_r(new U); print_r(new V); print_r([new U, 'k' => new V]);

echo print_r(new U, true), "\n";
"##);
    assert_eq!(out, r##"U Object
(
    [x] => 1
    [p:U:private] => 5
    [q:protected] => Array
        (
            [0] => 1
            [1] => 2
        )

    [7] => 
)
V Object
(
    [a:V:private] => 1
    [b:protected] => Array
        (
            [0] => 2
        )

    [c] => 
)
Array
(
    [0] => U Object
        (
            [x] => 1
            [p:U:private] => 5
            [q:protected] => Array
                (
                    [0] => 1
                    [1] => 2
                )

            [7] => 
        )

    [k] => V Object
        (
            [a:V:private] => 1
            [b:protected] => Array
                (
                    [0] => 2
                )

            [c] => 
        )

)
U Object
(
    [x] => 1
    [p:U:private] => 5
    [q:protected] => Array
        (
            [0] => 1
            [1] => 2
        )

    [7] => 
)

"##);
}

#[test]
fn intl_calendar() {
    let out = run(r#"
date_default_timezone_set('UTC'); ini_set('intl.default_locale', 'en_US');
$c = IntlCalendar::createInstance('America/New_York', 'en_US');
echo get_class($c), '|', $c->getType(), '|', $c->getTimeZone()->getID(), '|', $c->getFirstDayOfWeek(), "\n";
$c->setTime(1700000000000.0);
echo $c->get(IntlCalendar::FIELD_YEAR), '-', $c->get(2), '-', $c->get(5), ' ', $c->get(11), '|', $c->get(15), '|', var_export($c->inDaylightTime(), true), "\n";
$c->add(IntlCalendar::FIELD_MONTH, 3); $c->roll(5, 20); echo $c->getTime(), '|', $c->get(5), "\n";
$c->setDate(2024, 1, 29); $c->setDateTime(2020, 5, 6, 7, 8); echo $c->getTime(), '|', $c->getActualMaximum(5), '|', $c->getMaximum(5), "\n";
$c->clear(14); echo var_export($c->isSet(14), true), '|'; $c->clear(); echo $c->getTime(), "\n";
$d = IntlCalendar::createInstance('UTC'); $d->setTime(0.0); $e = clone $d; $e->add(13, 1);
echo var_export([$d->before($e), $d->after($e), $d->equals($e), $d->isEquivalentTo($e), $d == $e], true), "\n";
echo $d->fieldDifference(86400000.0 * 40, IntlCalendar::FIELD_MONTH), '|', $d->getTime(), '|', var_export($d->isWeekend(), true), '|', $d->getDayOfWeekType(1), "\n";
$d->setLenient(false); $d->set(2, 20); var_dump($d->get(1)); echo $d->getErrorMessage(), "\n"; $d->setLenient(true);
$d->setTimeZone(new DateTimeZone('+02:00')); echo $d->getTimeZone()->getID(), '|', $d->toDateTime()->format('c e'), "\n";
$f = IntlCalendar::fromDateTime(new DateTime('2024-03-05 14:07:09.5', new DateTimeZone('Asia/Kolkata')), 'de_DE');
echo $f->getTime(), '|', $f->getTimeZone()->getID(), '|', $f->getLocale(1), '|', $f->getFirstDayOfWeek(), "\n";
$j = IntlCalendar::createInstance('UTC', 'ja_JP@calendar=japanese'); $j->setTime(1700000000000.0);
echo get_class($j), '|', $j->getType(), '|', $j->get(0), '|', $j->get(1), "\n";
foreach (['get(99)' => fn() => $c->get(99), 'dow' => fn() => $c->setFirstDayOfWeek(9), 'tz' => fn() => $c->setTimeZone('Bad/Zone'),
          'ctor' => fn() => new IntlCalendar(), 'proc' => fn() => intlcal_get($c, -1)] as $k => $fn) {
    try { $fn(); } catch (Throwable $x) { echo $k, ': ', get_class($x), ': ', $x->getMessage(), "\n"; }
}
$g = IntlGregorianCalendar::createFromDateTime(2024, 1, 29, 12, 0, 0);
echo $g->getTime(), '|', var_export([$g->isLeapYear(2024), $g->isLeapYear(1900)], true), '|', $g->getGregorianChange(), "\n";
$g2 = new IntlGregorianCalendar('UTC', 'fr_FR'); echo $g2->getTimeZone()->getID(), '|', $g2->getLocale(1), "\n";
print_r($j); var_dump((array)$j);
$df = new IntlDateFormatter('en_US', 0, 0, 'America/New_York', null, 'yyyy-MM-dd HH:mm:ss zzzz G');
echo get_class($df->getCalendarObject()), '|', $df->getTimeZone()->getID(), '|', $df->format($j), "\n";
echo IntlDateFormatter::formatObject($j, 'yyyy G zzzz', 'en_US'), "\n";
$df->setCalendar($j); var_dump($df->getCalendar()); echo $df->getTimeZoneId(), '|', $df->format(0), "\n";
$p = new IntlDateFormatter('en_US', -1, -1, 'UTC', 1, 'yyyy-MM-dd HH:mm:ss.SSS');
echo $p->parseToCalendar('2024-03-05 10:20:30.250'), '|', $p->getCalendarObject()->getTime(), "\n";
print_r($p->localtime('2024-03-05 10:20:30.000')); var_dump($p->localtime('nope'), $p->getErrorMessage());
"#);
    assert_eq!(out, r#"IntlGregorianCalendar|gregorian|America/New_York|1
2023-10-14 17|-18000000|false
1707171200000|5
1591441700000|30|31
false|18000000
array (
  0 => true,
  1 => false,
  2 => false,
  3 => true,
  4 => true,
)
1|2678400000|true|1
bool(false)
IntlCalendar::get(): Call to ICU method has failed: U_ILLEGAL_ARGUMENT_ERROR
GMT+02:00|1971-09-01T00:00:00+02:00 +02:00
1709627829000|Asia/Kolkata|de_DE|2
IntlCalendar|japanese|236|5
get(99): ValueError: IntlCalendar::get(): Argument #1 ($field) must be a valid field
dow: ValueError: IntlCalendar::setFirstDayOfWeek(): Argument #1 ($dayOfWeek) must be a valid day of the week
tz: IntlException: IntlCalendar::setTimeZone(): No such time zone: "Bad/Zone"
ctor: Error: Call to private IntlCalendar::__construct() from global scope
proc: ValueError: intlcal_get(): Argument #2 ($field) must be a valid field
1709208000000|array (
  0 => true,
  1 => false,
)|-12219292800000
UTC|fr_FR
IntlCalendar Object
(
    [valid] => 1
    [type] => japanese
    [timeZone] => Array
        (
            [valid] => 1
            [id] => UTC
            [rawOffset] => 0
            [currentOffset] => 0
        )

    [locale] => ja_JP
    [fields] => Array
        (
            [era] => 236
            [year] => 5
            [month] => 10
            [week of year] => 46
            [week of month] => 3
            [day of year] => 318
            [day of month] => 14
            [day of week] => 3
            [day of week in month] => 2
            [AM/PM] => 1
            [hour] => 10
            [hour of day] => 22
            [minute] => 13
            [second] => 20
            [millisecond] => 0
            [zone offset] => 0
            [DST offset] => 0
            [year for week of year] => 2023
            [localized day of week] => 3
            [extended year] => 2023
            [julian day] => 2460263
            [milliseconds in day] => 80000000
            [is leap month] => 0
        )

)
array(0) {
}
IntlGregorianCalendar|America/New_York|2023-11-14 17:13:20 Eastern Standard Time AD
0005 Reiwa Coordinated Universal Time
bool(false)
UTC|0045-01-01 00:00:00 Coordinated Universal Time Shōwa
1709634030|1709634030250
Array
(
    [tm_sec] => 30
    [tm_min] => 20
    [tm_hour] => 10
    [tm_year] => 124
    [tm_mday] => 5
    [tm_wday] => 2
    [tm_yday] => 65
    [tm_mon] => 2
    [tm_isdst] => 0
)
bool(false)
string(66) "IntlDateFormatter::localtime(): Date parsing failed: U_PARSE_ERROR"
"#);
}

#[test]
fn resource_bundle() {
    let out = run(r#"
ini_set('intl.default_locale', 'en_US');
$b = new ResourceBundle('de_CH', null);
var_dump(count($b), $b->get('Version'), $b['Version']);
$de = new ResourceBundle('de', null); $cal = $de['calendar']['gregorian']['monthNames']['format']['wide'];
var_dump(get_class($cal), count($cal), $cal[0], $cal->get(11), $cal[12], $cal->getErrorMessage());
var_dump($b->get('nonexistent'), $b->getErrorCode(), $b->getErrorMessage());
foreach ($b as $k => $v) { echo $k, ':', is_object($v) ? get_class($v) : var_export($v, true), "\n"; }
foreach ($cal as $k => $v) { echo "$k=$v "; } echo "\n";
$x = new ResourceBundle('de_CH', null, false); var_dump($x->get('Version'), $x->getErrorMessage(), get_class($x->get('calendar')));
var_dump($de->get('Version', false), $de->getErrorMessage());
$sup = new ResourceBundle('supplementalData', 'ICUDATA', false); var_dump($sup['weekData']['001'], $sup['codeMappings'][0][0]);
var_dump((new ResourceBundle('', 'ICUDATA-curr'))['Currencies']['USD'][1]);
$l = ResourceBundle::getLocales(''); var_dump(count($l) > 100, in_array('de_CH', $l), resourcebundle_locales('/nonexistent'), intl_get_error_message());
var_dump(resourcebundle_create('xx', '/nonexistent/dir'), intl_get_error_message(), resourcebundle_get($cal, 3), resourcebundle_count($cal));
function inner($c) { $c['nope']; return $c->getErrorMessage(); } var_dump(inner($de['calendar']));
foreach ([fn() => $cal[''], fn() => $cal[true], fn() => $cal->get(''), fn() => isset($cal[1]), fn() => $cal['a'] = 1, fn() => clone $cal,
          fn() => serialize($cal), fn() => new ResourceBundle('xx', '/nonexistent/dir')] as $f) {
    try { var_dump($f()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
var_dump($cal, (array)$cal, json_encode($cal), $cal[50] ?? 'dflt', get_class($cal->getIterator()));
"#);
    assert_eq!(out, r#"int(6)
string(2) "48"
string(2) "48"
string(14) "ResourceBundle"
int(12)
string(6) "Januar"
string(8) "Dezember"
NULL
string(65) "main(): Cannot load resource element 12: U_MISSING_RESOURCE_ERROR"
NULL
int(2)
string(91) "ResourceBundle::get(): Cannot load resource element 'nonexistent': U_MISSING_RESOURCE_ERROR"
ExemplarCharacters:false
ExemplarCharactersNumbers:false
NumberElements:ResourceBundle
calendar:ResourceBundle
fields:ResourceBundle
parse:ResourceBundle
0= 1= 2= 3= 4= 5= 6= 7= 8= 9= 10= 11= 
NULL
string(87) "ResourceBundle::get(): Cannot load resource element 'Version': U_MISSING_RESOURCE_ERROR"
string(14) "ResourceBundle"
NULL
string(109) "ResourceBundle::get(): Cannot load element 'Version' without fallback from to (null): U_USING_DEFAULT_WARNING"
array(6) {
  [0]=>
  int(2)
  [1]=>
  int(1)
  [2]=>
  int(7)
  [3]=>
  int(0)
  [4]=>
  int(1)
  [5]=>
  int(86400000)
}
string(2) "AA"
string(3) "USD"
bool(true)
bool(true)
bool(false)
string(77) "resourcebundle_locales(): Cannot fetch locales list: U_MISSING_RESOURCE_ERROR"
NULL
string(85) "resourcebundle_create(): Cannot load libICU resource bundle: U_MISSING_RESOURCE_ERROR"
string(5) "April"
int(12)
string(70) "inner(): Cannot load resource element 'nope': U_MISSING_RESOURCE_ERROR"
ValueError: Offset must not be empty
TypeError: Cannot access offset of type bool on ResourceBundle
ValueError: ResourceBundle::get(): Argument #1 ($index) must not be empty
Error: Cannot use object of type ResourceBundle as array
Error: Cannot use object of type ResourceBundle as array
Error: Trying to clone an uncloneable object of class ResourceBundle
Exception: Serialization of 'ResourceBundle' is not allowed
IntlException: ResourceBundle::__construct(): Cannot load libICU resource bundle
object(ResourceBundle)#3 (0) {
}
array(0) {
}
string(2) "{}"
string(4) "dflt"
string(16) "InternalIterator"
"#);
}

#[test]
fn list_formatter_pattern_generator_likely_subtags() {
    let out = run(r#"
ini_set('intl.default_locale', 'en_US');
var_dump(Locale::addLikelySubtags('de'), locale_add_likely_subtags('zh_TW'), Locale::minimizeSubtags('de_Latn_DE'), locale_minimize_subtags('en_Latn_US'), Locale::addLikelySubtags(''), Locale::minimizeSubtags('und'));
try { var_dump(Locale::addLikelySubtags(str_repeat('a', 200))); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump(intl_get_error_message());
$l = new IntlListFormatter('en_US'); var_dump($l->format(['a', 'b', 'c']), $l->format([]), $l->format([1, 2.5, true]));
$o = new IntlListFormatter('de', IntlListFormatter::TYPE_OR, IntlListFormatter::WIDTH_SHORT); var_dump($o->format(['x', 'y', 'z']));
$u = new IntlListFormatter('en', IntlListFormatter::TYPE_UNITS, IntlListFormatter::WIDTH_NARROW); var_dump($u->format(['3 ft', '7 in']), $l->getErrorCode(), $l->getErrorMessage());
try { new IntlListFormatter('en', 9); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { new IntlListFormatter('en', 0, 9); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { $l->format([[1]]); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { $l->format([new stdClass]); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump($l); try { clone $l; } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
$g = new IntlDatePatternGenerator('de_DE'); var_dump($g->getBestPattern('yMMMd'), $g->getBestPattern('jmm'), IntlDatePatternGenerator::create('en_US')->getBestPattern('yMd'), IntlDatePatternGenerator::create()->getBestPattern('MMMMd'));
var_dump($g->getBestPattern(''), $g->getBestPattern("\xff"), intl_get_error_message());
var_dump($g);
try { clone $g; } catch (Throwable $e) { echo $e->getMessage(), "\n"; } try { new IntlDatePatternGenerator(str_repeat("a", 200)); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; } var_dump(IntlDatePatternGenerator::create(str_repeat("a", 200)), intl_get_error_message()); try { new IntlListFormatter(str_repeat("a", 200)); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
"#);
    assert_eq!(out, r#"string(10) "de_Latn_DE"
string(10) "zh_Hant_TW"
string(2) "de"
string(2) "en"
string(10) "en_Latn_US"
string(2) "en"
bool(false)
string(68) "Locale::addLikelySubtags(): invalid locale: U_ILLEGAL_ARGUMENT_ERROR"
string(11) "a, b, and c"
string(0) ""
string(13) "1, 2.5, and 1"
string(11) "x, y oder z"
string(9) "3 ft 7 in"
int(0)
string(12) "U_ZERO_ERROR"
ValueError: IntlListFormatter::__construct(): Argument #2 ($type) must be one of IntlListFormatter::TYPE_AND, IntlListFormatter::TYPE_OR, or IntlListFormatter::TYPE_UNITS
ValueError: IntlListFormatter::__construct(): Argument #3 ($width) must be one of IntlListFormatter::WIDTH_WIDE, IntlListFormatter::WIDTH_SHORT, or IntlListFormatter::WIDTH_NARROW

Warning: Array to string conversion in intl.php on line 11
Error: Object of class stdClass could not be converted to string
object(IntlListFormatter)#1 (0) {
}
Trying to clone an uncloneable object of class IntlListFormatter
string(8) "d. MMM y"
string(5) "HH:mm"
string(5) "M/d/y"
string(6) "MMMM d"
string(0) ""
bool(false)
string(102) "IntlDatePatternGenerator::getBestPattern(): Skeleton is not a valid UTF-8 string: U_INVALID_CHAR_FOUND"
object(IntlDatePatternGenerator)#4 (0) {
}
IntlException: IntlDatePatternGenerator::__construct(): Locale string too long, should be no longer than 156 characters
NULL
string(125) "IntlDatePatternGenerator::create(): Locale string too long, should be no longer than 156 characters: U_ILLEGAL_ARGUMENT_ERROR"
ValueError: IntlListFormatter::__construct(): Argument #1 ($locale) must be less than or equal to 156 characters
"#);
}

#[test]
fn uconverter_normalizer_idn_error_modes() {
    let out = run(r#"
var_dump(bin2hex(UConverter::transcode("caf\xe9", 'UTF-8', 'latin1')), bin2hex(UConverter::transcode("\xe2\x82\xac", 'ISO-8859-1', 'UTF-8', ['to_subst' => '?'])));
var_dump(UConverter::transcode("x", 'nope-enc', 'UTF-8'), intl_get_error_message());
$c = new UConverter('UTF-8', 'ISO-8859-1');
var_dump($c->getSourceEncoding(), $c->getDestinationEncoding(), $c->getSourceType(), bin2hex($c->getSubstChars()), $c->convert("caf\xe9"), bin2hex($c->convert("café", true)));
var_dump($c->setSourceEncoding('bogus'), $c->getErrorCode(), $c->getErrorMessage(), UConverter::reasonText(UConverter::REASON_ILLEGAL), UConverter::getAliases('latin1')[4]);
try { new UConverter('bogus'); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump($c, (array)$c, clone $c == $c);
class C2 extends UConverter {
  function toUCallback(int $reason, string $source, string $codeUnits, &$error): array|string|int|null { echo "to: $reason [$source] ", bin2hex($codeUnits), " $error\n"; return parent::toUCallback($reason, $source, $codeUnits, $error); }
  function fromUCallback(int $reason, array $source, int $codePoint, &$error): array|string|int|null { echo "from: $reason ", json_encode($source), " $codePoint $error\n"; return parent::fromUCallback($reason, $source, $codePoint, $error); }
}
$k = new C2('ISO-8859-1', 'UTF-8'); var_dump(bin2hex($k->convert("\xffa\xe2\x82\xacb")), bin2hex($k->convert("x\xe2\x82")), $k->getErrorMessage()); unset($k);
class C3 extends UConverter { function toUCallback(int $r, string $s, string $cu, &$e): array|string|int|null { echo "t$r "; if ($r < 3) { $e = 0; return [0x1F600, 'é', null]; } return null; }
  function fromUCallback(int $r, array $s, int $cp, &$e): array|string|int|null { echo "f$r "; if ($r < 3) { $e = 0; return [65, 'xy']; } return null; } }
$d = new C3('ASCII', 'UTF-8'); var_dump(bin2hex($d->convert("a\xffb\xc3\xa9"))); unset($d); echo "\n";
class C4 extends UConverter { function toUCallback(int $r, string $s, string $cu, &$e): array|string|int|null { return 'Q'; } }
$e = new C4('ASCII', 'UTF-8'); var_dump($e->convert("ab"), $e->getErrorCode(), $e->getErrorMessage(), $e->convert("a\xff"), $e->getErrorMessage()); unset($e);
class C5 extends UConverter { public $mine = 1; }
$f = new C5('ASCII', 'UTF-8'); var_dump($f->convert("a\xffb\xc3\xa9"), $f); unset($f);
var_dump(Normalizer::normalize("ＡＢＣ Straße ﬁ", Normalizer::NFKC_CF), Normalizer::getRawDecomposition('가'), normalizer_get_raw_decomposition('ab'), intl_get_error_message(), Normalizer::normalize("a\xff"), intl_get_error_message());
try { Normalizer::normalize('x', 99); } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
$i = null; var_dump(idn_to_ascii('Bücher.de', IDNA_DEFAULT, INTL_IDNA_VARIANT_UTS46, $i), $i, idn_to_ascii('a..b'), idn_to_ascii('ⅷ.com'), idn_to_utf8('xn--bcher-kva.de'));
ini_set('intl.use_exceptions', 1);
try { (new NumberFormatter('en', NumberFormatter::DECIMAL))->parse('abc'); } catch (IntlException $e) { echo $e->getMessage(), ' @', $e->getLine(), "\n"; }
ini_set('intl.use_exceptions', 0);
"#);
    assert_eq!(out, r#"string(10) "636166c3a9"
string(2) "3f"
bool(false)
string(93) "UConverter::transcode(): Error setting encoding: 4 - U_FILE_ACCESS_ERROR: U_FILE_ACCESS_ERROR"
string(10) "ISO-8859-1"
string(5) "UTF-8"
int(3)
string(2) "1a"
string(5) "café"
string(8) "636166e9"
bool(false)
int(4)
string(91) "UConverter::setSourceEncoding(): returned error 4: U_FILE_ACCESS_ERROR: U_FILE_ACCESS_ERROR"
string(14) "REASON_ILLEGAL"
string(6) "latin1"
IntlException: UConverter::__construct(): returned error 4: U_FILE_ACCESS_ERROR
object(UConverter)#1 (0) {
}
array(0) {
}
bool(true)
to: 3 []  0
to: 1 [a€b] ff 12
to: 3 []  0
to: 1 [a€b] ff 12
from: 3 [] 0 0
from: 0 [65533] 65533 10
from: 0 [8364] 8364 10
from: 3 [] 0 0
from: 0 [65533] 65533 10
from: 0 [8364] 8364 10
to: 3 []  0
to: 1 [] e282 11
to: 3 []  0
to: 1 [] e282 11
from: 3 [] 0 0
from: 0 [65533] 65533 10
from: 3 [] 0 0
from: 0 [65533] 65533 10
string(16) "efbfbd61efbfbd62"
string(8) "78efbfbd"
string(12) "U_ZERO_ERROR"
to: 4 []  0
from: 4 [] 0 0
to: 4 []  0
from: 4 [] 0 0
t3 t1 t3 t1 f3 f0 f0 f0 f3 f0 f0 f0 string(22) "6141787941787962417879"
t4 f4 t4 f4 
string(2) "ab"
int(15)
string(90) "UConverter::convert(): Buffer overrun 1 bytes needed, 0 available: U_BUFFER_OVERFLOW_ERROR"
bool(false)
string(84) "UConverter::convert(): returned error 12: U_ILLEGAL_CHAR_FOUND: U_ILLEGAL_CHAR_FOUND"
string(8) "a�b�"
object(C5)#2 (1) {
  ["mine"]=>
  int(1)
}
string(14) "abc strasse fi"
string(6) "가"
NULL
string(125) "normalizer_get_raw_decomposition(): Input string must be exactly one UTF-8 encoded code point long.: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(86) "Normalizer::normalize(): Error converting input string to UTF-16: U_INVALID_CHAR_FOUND"
Normalizer::normalize(): Argument #2 ($form) must be a a valid normalization form
string(16) "xn--bcher-kva.de"
array(3) {
  ["result"]=>
  string(16) "xn--bcher-kva.de"
  ["isTransitionalDifferent"]=>
  bool(false)
  ["errors"]=>
  int(0)
}
bool(false)
string(8) "viii.com"
string(10) "bücher.de"
NumberFormatter::parse(): Number parsing failed @25
"#);
}

#[test]
fn transliterator_clone_rules_based() {
    let out = run(r#"
$t = Transliterator::createFromRules('a > b; c > d;');
$c = clone $t;
unset($t);
var_dump($c, $c->transliterate('abcabc'), $c->id);
print_r($c); echo "\n"; var_export($c); echo "\n"; var_dump((array)$c, get_object_vars($c), json_encode($c));
$u = Transliterator::create('Latin-ASCII'); $v = clone $u; var_dump($v->transliterate('Ærøskøbing'), $u == $v);
var_dump(count((new ReflectionClass('Transliterator'))->getProperties()), array_map(fn($p) => $p->name, (new ReflectionObject($v))->getProperties()), $u == Transliterator::create("Any-Latin"), $u < $v, $u <=> $v);
"#);
    assert_eq!(out, r#"object(Transliterator)#2 (1) {
  ["id"]=>
  string(13) "RulesTransPHP"
}
string(6) "bbdbbd"
string(13) "RulesTransPHP"
Transliterator Object
(
    [id] => RulesTransPHP
)

\Transliterator::__set_state(array(
   'id' => 'RulesTransPHP',
))
array(1) {
  ["id"]=>
  string(13) "RulesTransPHP"
}
array(1) {
  ["id"]=>
  string(13) "RulesTransPHP"
}
string(22) "{"id":"RulesTransPHP"}"
string(11) "AEroskobing"
bool(true)
int(1)
array(1) {
  [0]=>
  string(2) "id"
}
bool(false)
bool(false)
int(0)
"#);
}

#[test]
fn locale_ported_from_locale_methods() {
    let out = run(r#"
foreach (['i-enochian', 'zh-min', 'x-AAAAAA', 'sl_IT_nedis-a-kirti-x-xyz', 'de-CH-x-phonebk', 'en-US-u-islamCal'] as $l) {
    echo $l, ': ', json_encode(Locale::parseLocale($l)), ' ', json_encode(locale_get_all_variants($l)), ' ', json_encode(Locale::getKeywords($l)), ' ', var_export(Locale::getRegion($l), true), "\n";
}
var_dump(Locale::getDisplayLanguage('art-lojban', 'en'), locale_get_display_script('i-enochian', 'en'));
foreach ([fn() => Locale::getAllVariants("a\0b"), fn() => locale_lookup(['en'], "x\0"), fn() => Locale::filterMatches('de', "d\0e")] as $f) {
    try { $f(); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
}
var_dump(Locale::getDisplayName(str_repeat('a', 158)), intl_get_error_message());
var_dump(locale_compose(['language' => 'en', 'region' => 1]), intl_get_error_message());
var_dump(Locale::lookup([], 'fr_FR', false, 'en-US'), locale_lookup([''], 'de-DE', false, 'en-US'), intl_get_error_message());
var_dump(idn_to_ascii(str_repeat('a.', 126) . 'aaaa', 0, INTL_IDNA_VARIANT_UTS46, $info), $info, STRLEN('ab'));
"#);
    assert_eq!(out, r#"i-enochian: {"grandfathered":"i-enochian"} [] {"x":"i-enochian"} NULL
zh-min: {"grandfathered":"zh-min"} [] null NULL
x-AAAAAA: {"private0":"AAAAAA"} [] {"x":"aaaaaa"} ''
sl_IT_nedis-a-kirti-x-xyz: {"language":"sl","region":"IT","variant0":"NEDIS","private0":"xyz"} ["NEDIS"] null 'IT'
de-CH-x-phonebk: {"language":"de","region":"CH","private0":"phonebk"} [] {"x":"phonebk"} 'CH'
en-US-u-islamCal: {"language":"en","region":"US"} [] {"attribute":"islamcal"} 'US'
string(6) "Lojban"
bool(false)
Locale::getAllVariants(): Argument #1 ($locale) must not contain any null bytes
locale_lookup(): Argument #2 ($locale) must not contain any null bytes
Locale::filterMatches(): Argument #2 ($locale) must not contain any null bytes
bool(false)
string(65) "Locale::getDisplayName(): name too long: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(83) "locale_compose(): parameter array element is not a string: U_ILLEGAL_ARGUMENT_ERROR"
string(0) ""
string(5) "en-US"
string(74) "locale_lookup(): unable to canonicalize lang_tag: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
array(0) {
}
int(2)
"#);
}

#[test]
fn grapheme_icu_search_substr_levenshtein() {
    let out = run(r#"
$h = "aa\u{030A}bco\u{0308}o";
var_dump(grapheme_strpos($h, 'o'), grapheme_stripos("ABC\u{00C9}", "\u{00E9}"), grapheme_strrpos($h, 'o', -2), grapheme_strripos("x\u{00E9}y\u{00C9}", "\u{00E9}"));
var_dump(grapheme_strstr("e\u{0301}x\u{00E9}pe\u{0301}x", "\u{00E9}"), grapheme_stristr("😀abc😀abc", 'BC', true), grapheme_strstr("😀😀abc", 'c'));
var_dump(grapheme_substr("ñaño", 1, -1), grapheme_substr("ñaño", -10, 2), grapheme_substr("abc", 5), grapheme_strlen("e\u{0301}\r\n"), grapheme_strlen("\xff"));
var_dump(grapheme_strpos(haystack: "Straße", needle: "SS", locale: "de"), grapheme_stripos("istanbul", "İ", 0, "tr"), grapheme_levenshtein("ñu", "nu", locale: "en"));
foreach ([fn() => grapheme_strpos("ab", "a", 5), fn() => grapheme_levenshtein("a", "b", 0), fn() => grapheme_substr("x", 1, 1, "a\0b"), fn() => grapheme_extract("abc", -1, 9)] as $f) {
    try { var_dump($f()); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
}
var_dump(grapheme_extract("abc", 1, 0, 7, $n), $n, intl_get_error_message());
"#);
    assert_eq!(out, r#"int(5)
int(3)
bool(false)
int(3)
string(11) "éxépéx"
string(6) "😀ab"
string(0) ""
string(3) "añ"
string(3) "ña"
string(0) ""
int(2)
NULL
bool(false)
int(0)
int(1)
grapheme_strpos(): Argument #3 ($offset) must be contained in argument #1 ($haystack)
grapheme_levenshtein(): Argument #3 ($insertion_cost) must be greater than 0 and less than or equal to 1073741823
grapheme_substr(): Argument #4 ($locale) must not contain any null bytes
grapheme_extract(): Argument #3 ($type) must be one of GRAPHEME_EXTR_COUNT, GRAPHEME_EXTR_MAXBYTES, or GRAPHEME_EXTR_MAXCHARS
bool(false)
int(7)
string(75) "grapheme_extract(): start not contained in string: U_ILLEGAL_ARGUMENT_ERROR"
"#);
}

#[test]
fn unconstructed_objects() {
    let out = run(r#"
class C2 extends Collator { function __construct() {} }
class N2 extends NumberFormatter { function __construct() {} }
class Z2 extends IntlTimeZone { function __construct() {} }
$tests = [
    fn() => (new C2)->compare('a', 'b'), fn() => (new N2)->format(1), fn() => clone new N2, fn() => clone new Z2,
    fn() => (new Z2)->getID(), fn() => (new N2)->getErrorCode(),
    fn() => (new NumberFormatter('en', NumberFormatter::DECIMAL))->__construct('en', NumberFormatter::DECIMAL),
    fn() => IntlGregorianCalendar::createFromDate(2024, 0, 1)->equals((new ReflectionClass(IntlGregorianCalendar::class))->newInstanceWithoutConstructor()),
    fn() => intlcal_is_equivalent_to(IntlGregorianCalendar::createFromDate(2024, 0, 1), (new ReflectionClass(IntlGregorianCalendar::class))->newInstanceWithoutConstructor()),
];
foreach ($tests as $t) { try { var_dump($t()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; } }
print_r(new Z2); echo "\n";
try { $d = new IntlDateFormatter('en', 1, 1); $d->__construct('en', 1, 1); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
"#);
    assert_eq!(out, r#"Error: Object not initialized
Error: Found unconstructed NumberFormatter
Error: Cannot clone uninitialized NumberFormatter
Error: Cannot clone uninitialized IntlTimeZone
Error: Found unconstructed IntlTimeZone
int(0)
Error: NumberFormatter object is already constructed
Error: IntlCalendar::equals(): Argument #2 is uninitialized
Error: intlcal_is_equivalent_to(): Argument #2 ($other) is uninitialized
Z2 Object
(
    [valid] => 
)

IntlException: IntlDateFormatter::__construct(): cannot call constructor twice
"#);
}

#[test]
fn null_args_parse_errors_internal_locations() {
    let out = run(r#"
set_error_handler(function ($n, $s, $f, $l) { echo "E$n: $s @$l\n"; return true; });
var_dump(locale_get_primary_language(null), grapheme_strlen(null), (new NumberFormatter('en', NumberFormatter::DECIMAL))->format(null));
try { new MessageFormatter(); } catch (ArgumentCountError $e) { echo $e->getMessage(), ' @', $e->getLine(), ' ', $e->getFile() === __FILE__ ? 'caller' : 'other', "\n"; }
var_dump(MessageFormatter::formatMessage('en', 'some {wrong.format}', []), intl_get_error_message());
var_dump(MessageFormatter::parseMessage('en', '{0,whatever}', 'x'), intl_get_error_message());
var_dump(Transliterator::createFromRules('ffff'), intl_get_error_message());
"#);
    assert_eq!(out, r#"E8192: locale_get_primary_language(): Passing null to parameter #1 ($locale) of type string is deprecated @3
E8192: grapheme_strlen(): Passing null to parameter #1 ($string) of type string is deprecated @3
E8192: NumberFormatter::format(): Passing null to parameter #1 ($num) of type int|float is deprecated @3
string(2) "en"
int(0)
string(1) "0"
MessageFormatter::__construct() expects exactly 2 arguments, 0 given @4 caller
bool(false)
string(151) "MessageFormatter::formatMessage(): pattern syntax error (parse error at offset 6, after "some {", before or at "wrong.format}"): U_PATTERN_SYNTAX_ERROR"
bool(false)
string(93) "MessageFormatter::parseMessage(): Creating message formatter failed: U_ILLEGAL_ARGUMENT_ERROR"
NULL
string(148) "Transliterator::createFromRules(): unable to create ICU transliterator from rules (parse error at offset 0, before or at "ffff"): U_MISSING_OPERATOR"
"#);
}

#[test]
fn message_formatter_format_argument_checks() {
    let out = run(r#"
set_error_handler(function ($n, $s) { echo "E$n: $s\n"; return true; });
$cases = [
  ['{a,number} {a,date}', ['a' => 1]],
  ['{0} {1}', [-1 => 'x']],
  ['{0}', [0 => "\xff"]],
  ['{a}', ["\xffb" => 'x']],
  ['{0}', [0 => [1]]],
  ['{a} {a}', ['a' => 'ok']],
];
foreach ($cases as [$p, $v]) {
    $mf = new MessageFormatter('en_US', $p);
    var_dump($mf->format($v), intl_get_error_code(), strtr(intl_get_error_message(), "\xff", '?'));
}
"#);
    assert_eq!(out, r#"bool(false)
int(65804)
string(97) "MessageFormatter::format(): Inconsistent types declared for an argument: U_ARGUMENT_TYPE_MISMATCH"
bool(false)
int(1)
string(91) "MessageFormatter::format(): Found negative or too large array key: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
int(10)
string(92) "MessageFormatter::format(): Invalid UTF-8 data in string argument: '?': U_INVALID_CHAR_FOUND"
bool(false)
int(10)
string(90) "MessageFormatter::format(): Invalid UTF-8 data in argument key: '?b': U_INVALID_CHAR_FOUND"
E2: Array to string conversion
string(5) "Array"
int(0)
string(12) "U_ZERO_ERROR"
string(5) "ok ok"
int(0)
string(12) "U_ZERO_ERROR"
"#);
}

#[test]
fn calendar_int32_ranges_and_variants_php_857() {
    // Expected per the php-8.5.7 .phpt files (8.5.4 numbered these arguments differently).
    let out = run(r#"
set_error_handler(function ($n, $s) { return true; });
$c = new IntlGregorianCalendar(NULL, 'pt_PT');
$t = [
    fn() => $c->set(1, 2, 3, 4, 5, 6, 7),
    fn() => $c->set(1, 2, 3, 4),
    fn() => $c->set(-1, 2),
    fn() => intlcal_set($c, -1, 2),
    fn() => intlcal_set($c, 1, PHP_INT_MAX),
    fn() => $c->setDate(1, 2, PHP_INT_MIN),
    fn() => $c->setDateTime(1, 2, 3, 4, 5, PHP_INT_MAX),
    fn() => IntlGregorianCalendar::createFromDate(PHP_INT_MAX, 1, 1),
    fn() => new IntlGregorianCalendar(1, 2, 3, 4, 5, 6, 7),
    fn() => new IntlGregorianCalendar(1, 2, NULL, 4),
    fn() => new IntlGregorianCalendar(1, 2, 3, 4, 5, []),
    fn() => new IntlGregorianCalendar(1, PHP_INT_MAX, 3),
    fn() => $c->__construct(),
];
foreach ($t as $f) {
    try { $f(); echo "ok\n"; } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
"#);
    assert_eq!(out, r#"ArgumentCountError: IntlCalendar::set() expects at most 6 arguments, 7 given
ArgumentCountError: IntlCalendar::set() has no variant with exactly 4 parameters
ValueError: IntlCalendar::set(): Argument #1 ($year) must be a valid field
ValueError: intlcal_set(): Argument #2 ($year) must be a valid field
ValueError: intlcal_set(): Argument #3 ($month) must be between -2147483648 and 2147483647
ValueError: IntlCalendar::setDate(): Argument #3 ($dayOfMonth) must be between -2147483648 and 2147483647
ValueError: IntlCalendar::setDateTime(): Argument #6 ($second) must be between -2147483648 and 2147483647
ValueError: IntlGregorianCalendar::createFromDate(): Argument #1 ($year) must be between -2147483648 and 2147483647
ArgumentCountError: Too many arguments
ArgumentCountError: No variant with 4 arguments (excluding trailing NULLs)
TypeError: IntlGregorianCalendar::__construct(): Argument #6 ($second) must be of type int, array given
ValueError: IntlGregorianCalendar::__construct(): Argument #2 ($localeOrMonth) must be between -2147483648 and 2147483647
Error: IntlGregorianCalendar object is already constructed
"#);
}

#[test]
fn timezone_calendar_argument_types() {
    let out = run(r#"
class X extends IntlTimeZone { function __construct() {} }
$df = new IntlDateFormatter('en_US', 0, 0, 'UTC');
$c = IntlCalendar::createInstance('UTC');
$t = [
    fn() => $df->setTimeZone([]),
    fn() => datefmt_set_timezone($df, []),
    fn() => new IntlDateFormatter(NULL, 0, 0, NULL, new stdClass),
    fn() => $df->setCalendar('x'),
    fn() => $c->setTimeZone([]),
    fn() => intlcal_set_time_zone($c, []),
    fn() => IntlCalendar::createInstance([]),
    fn() => intlcal_create_instance(new X, NULL),
    fn() => IntlTimeZone::createEnumeration([]),
    fn() => IntlTimeZone::createEnumeration(new stdClass),
    fn() => IntlTimeZone::createTimeZoneIDEnumeration(IntlTimeZone::TYPE_ANY, '', PHP_INT_MAX),
    fn() => new IntlGregorianCalendar([]),
];
foreach ($t as $f) {
    try { $f(); echo "ok\n"; } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
"#);
    assert_eq!(out, r#"TypeError: IntlDateFormatter::setTimeZone(): Argument #1 ($timezone) must be of type object|string|null, array given
TypeError: datefmt_set_timezone(): Argument #2 ($timezone) must be of type object|string|null, array given
TypeError: IntlDateFormatter::__construct(): Argument #5 ($calendar) must be of type IntlCalendar|int|null, stdClass given
TypeError: IntlDateFormatter::setCalendar(): Argument #1 ($calendar) must be of type IntlCalendar|int|null, string given
TypeError: IntlCalendar::setTimeZone(): Argument #1 ($timezone) must be of type object|string|null, array given
TypeError: intlcal_set_time_zone(): Argument #2 ($timezone) must be of type object|string|null, array given
TypeError: IntlCalendar::createInstance(): Argument #1 ($timezone) must be of type object|string|null, array given
IntlException: intlcal_create_instance(): passed IntlTimeZone is not properly constructed
TypeError: IntlTimeZone::createEnumeration(): Argument #1 ($countryOrRawOffset) must be of type string|int|null, array given
TypeError: IntlTimeZone::createEnumeration(): Argument #1 ($countryOrRawOffset) must be of type string|int|null, stdClass given
ValueError: IntlTimeZone::createTimeZoneIDEnumeration(): Argument #3 ($rawOffset) must be between -2147483648 and 2147483647
TypeError: IntlGregorianCalendar::__construct(): Argument #1 ($timezoneOrYear) must be of type object|string|null, array given
"#);
}

#[test]
fn locale_length_canonicalization_pattern_offsets() {
    let out = run(r#"
ini_set('intl.use_exceptions', 0);
$long = str_repeat('x', 200);
var_dump(Collator::create($long), intl_get_error_message());
var_dump(NumberFormatter::create($long, NumberFormatter::DECIMAL), intl_get_error_message());
$f = new NumberFormatter('en', NumberFormatter::DECIMAL);
var_dump($f->setPattern("0.0 '"), $f->getErrorMessage());
foreach (['pt_PT.utf8', 'fr_CA@euro'] as $l) {
    echo (new NumberFormatter($l, NumberFormatter::DECIMAL))->getLocale(), ' ', (new IntlDateFormatter($l, 3, -1, 'UTC'))->getLocale(), "\n";
}
$tr = Transliterator::create('latin');
foreach ([[7, 6], [-1, -1], [0, -2]] as [$s, $e]) {
    try { transliterator_transliterate($tr, 'str', $s, $e); } catch (ValueError $x) { echo $x->getMessage(), "\n"; }
    try { $tr->transliterate('str', $s, $e); } catch (ValueError $x) { echo $x->getMessage(), "\n"; }
}
try { $f->__construct('en', 1); } catch (Error $x) { echo $x->getMessage(), ' ', intl_get_error_code(), "\n"; }
"#);
    assert_eq!(out, r#"NULL
string(109) "Collator::create(): Locale string too long, should be no longer than 156 characters: U_ILLEGAL_ARGUMENT_ERROR"
NULL
string(116) "NumberFormatter::create(): Locale string too long, should be no longer than 156 characters: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(102) "NumberFormatter::setPattern(): Error setting pattern value at line 0, offset 0: U_PATTERN_SYNTAX_ERROR"
pt_PT pt_PT
fr_CA fr_CA
transliterator_transliterate(): Argument #2 ($string) must be less than or equal to argument #3 ($end)
Transliterator::transliterate(): Argument #2 ($start) must be less than or equal to argument #3 ($end)
transliterator_transliterate(): Argument #2 ($string) must be greater than or equal to 0
Transliterator::transliterate(): Argument #2 ($start) must be greater than or equal to 0
transliterator_transliterate(): Argument #3 ($start) must be greater than or equal to -1
Transliterator::transliterate(): Argument #3 ($end) must be greater than or equal to -1
NumberFormatter object is already constructed 0
"#);
}

#[test]
fn charname_tz_utf8_breakiter_equality_calendar_equals() {
    let out = run(r#"
class A extends IntlGregorianCalendar { function __construct() {} }
print_r(new A); echo "\n";
var_dump(IntlChar::charName('A', 12345), intl_get_error_message());
try { datefmt_create('', 0, 0, "\xFF"); } catch (IntlException $e) { echo $e->getMessage(), "\n"; }
$it = IntlBreakIterator::createCodePointInstance();
$it->setText('abc');
$c = clone $it;
var_dump($it == $c);
$it->setText('xyz');
var_dump($it == $c);
$c->setText('xyz');
var_dump($it == $c);
$r = new IntlRuleBasedBreakIterator('.;');
try { $r->__construct('.;'); } catch (Error $e) { echo $e->getMessage(), "\n"; }
$g = IntlGregorianCalendar::createFromDateTime(2012, 1, 29, 16, 59, 59);
$j = IntlCalendar::createInstance(null, '@calendar=japanese');
$j->setTime($g->getTime());
var_dump($g->equals($j), intlcal_equals($j, $g));
"#);
    assert_eq!(out, r#"A Object
(
    [valid] => 
)

NULL
string(78) "IntlChar::charName(): Failure getting character name: U_ILLEGAL_ARGUMENT_ERROR"
datefmt_create(): Time zone identifier given is not a valid UTF-8 string
bool(true)
bool(false)
bool(true)
IntlRuleBasedBreakIterator object is already constructed
bool(true)
bool(true)
"#);
}

#[test]
fn format_object_checks_is_normalized_currency_type() {
    let out = run(r#"
class A extends IntlCalendar { function __construct() {} }
$cal = IntlCalendar::createInstance('UTC');
foreach ([[new stdClass, null], [new A, null], [$cal, -2], [$cal, [1, 2, 3]], [$cal, [[], 1]], [$cal, [1, -2]], [$cal, '']] as [$o, $f]) {
    var_dump(IntlDateFormatter::formatObject($o, $f), intl_get_error_message());
}
var_dump(Normalizer::isNormalized("\u{212B}"), intl_get_error_message());
$f = new NumberFormatter('en', NumberFormatter::DECIMAL);
foreach ([fn() => numfmt_format($f, 1, 4), fn() => numfmt_parse($f, '1', 4), fn() => $f->parse('1', 4)] as $c) {
    try { $c(); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
}
"#);
    assert_eq!(out, r#"bool(false)
string(130) "IntlDateFormatter::formatObject(): the passed object must be an instance of either IntlCalendar or DateTimeInterface: U_ZERO_ERROR"
bool(false)
string(112) "IntlDateFormatter::formatObject(): bad IntlCalendar instance: not initialized properly: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(97) "IntlDateFormatter::formatObject(): the date/time format type is invalid: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(108) "IntlDateFormatter::formatObject(): bad format; if array, it must have two elements: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(130) "IntlDateFormatter::formatObject(): bad format; the date format (first element of the array) is not valid: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(131) "IntlDateFormatter::formatObject(): bad format; the time format (second element of the array) is not valid: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(80) "IntlDateFormatter::formatObject(): the format is empty: U_ILLEGAL_ARGUMENT_ERROR"
bool(false)
string(12) "U_ZERO_ERROR"
numfmt_format(): Argument #3 ($type) cannot be NumberFormatter::TYPE_CURRENCY constant, use numfmt_format_currency() function instead
numfmt_parse(): Argument #3 ($type) cannot be NumberFormatter::TYPE_CURRENCY constant, use numfmt_parse_currency() function instead
NumberFormatter::parse(): Argument #2 ($type) cannot be NumberFormatter::TYPE_CURRENCY constant, use NumberFormatter::parseCurrency() method instead
"#);
}

#[test]
fn datefmt_pattern_locale_resourcebundle_warning_index_range() {
    let out = run(r#"
$f = new IntlDateFormatter('ru_RU', IntlDateFormatter::FULL, IntlDateFormatter::FULL, 'UTC', null, 'd MMM');
echo $f->getLocale(), ' ', $f->format(0), "\n";
$r = new ResourceBundle('de_XX', null);
var_dump(intl_get_error_code(), intl_get_error_message(), $r->getErrorCode());
try { var_dump($r[0xFFFFFFFFF]); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
try { var_dump($r->get(-0xFFFFFFFFF)); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
"#);
    assert_eq!(out, r#"ru 1 янв.
int(-128)
string(24) "U_USING_FALLBACK_WARNING"
int(-128)
Index must be between -2147483648 and 2147483647
ResourceBundle::get(): Argument #1 ($index) index must be between -2147483648 and 2147483647
"#);
}

#[test]
fn collator_sort_regular_mixed_types() {
    let out = run(r#"
$c = new Collator('en_US');
foreach ([[5, '30', 2], ['b', 10, '9', 'a'], ['10', '9', 'x', 1.5], [true, 'abc', 0, null]] as $a) {
    $s = $a; $c->sort($s); echo json_encode($s), ' ';
    $s = $a; $c->asort($s); echo json_encode($s), "\n";
}
"#);
    assert_eq!(out, r#"[2,5,"30"] {"2":2,"0":5,"1":"30"}
["9",10,"a","b"] {"2":"9","1":10,"3":"a","0":"b"}
[1.5,"9","10","x"] {"3":1.5,"1":"9","0":"10","2":"x"}
[0,null,true,"abc"] {"2":0,"3":null,"0":true,"1":"abc"}
"#);
}

#[test]
fn handler_sees_every_queued_deprecation_error_level_object_sort() {
    let out = run(r#"
set_error_handler(function ($n, $s) { echo "Caught ($n): $s\n"; return true; });
new IntlDateFormatter(null, null, null);
new NumberFormatter('en', null);
ini_set('intl.error_level', E_WARNING);
ini_set('intl.error_level', 0);
restore_error_handler();
$a = [new stdClass, new stdClass];
var_dump((new Collator('en'))->sort($a));
"#);
    assert_eq!(out, r#"Caught (8192): IntlDateFormatter::__construct(): Passing null to parameter #2 ($dateType) of type int is deprecated
Caught (8192): IntlDateFormatter::__construct(): Passing null to parameter #3 ($timeType) of type int is deprecated
Caught (8192): NumberFormatter::__construct(): Passing null to parameter #2 ($style) of type int is deprecated
Caught (8192): ini_set(): Using a value different than 0 for intl.error_level is deprecated, as the intl.error_level INI setting is deprecated. Instead the intl.use_exceptions INI setting should be enabled to throw exceptions on errors or intl_get_error_code()/intl_get_error_message() should be used to manually deal with errors
bool(true)
"#);
}

#[test]
fn float_cast_warning_shortest_msgfmt_calendar_parse_offset() {
    let out = run(r#"
foreach ([PHP_INT_MAX * 16, NAN, 1e20, -1.5e19] as $x) { var_dump($x | 0); }
var_dump(1.5 | 0);
$cal = IntlCalendar::createInstance('UTC');
$cal->setTime(1336317965000.0);
echo (new MessageFormatter('en_US', '{0,date,yyyy-MM-dd HH:mm}'))->format([$cal]), "\n";
$fmt = new IntlDateFormatter('en_US', 0, 0, 'UTC', null, 'yyyy');
$o = 'offset';
try { $fmt->parseToCalendar('2026', $o); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
$o = 9;
var_dump($fmt->parseToCalendar('2026', $o));
"#);
    assert_eq!(out, r#"
Warning: The float 1.4757395258967641E+20 is not representable as an int, cast occurred in intl.php on line 2
int(0)

Warning: The float NAN is not representable as an int, cast occurred in intl.php on line 2

Deprecated: Implicit conversion from float NAN to int loses precision in intl.php on line 2
int(0)

Warning: The float 1.0E+20 is not representable as an int, cast occurred in intl.php on line 2
int(7766279631452241920)

Warning: The float -1.5E+19 is not representable as an int, cast occurred in intl.php on line 2
int(3446744073709551616)

Deprecated: Implicit conversion from float 1.5 to int loses precision in intl.php on line 3
int(1)
2012-05-06 15:26
IntlDateFormatter::parseToCalendar(): Argument #2 ($offset) must be of type int, string given
bool(false)
"#);
}

#[test]
fn mb_title_case_uses_icu_titlecase() {
    // MB_CASE_TITLE / mb_ucfirst use the titlecase mapping (ICU), not
    // uppercase: digraphs ǅ, SpecialCasing (ﬁ → Fi) unless *_SIMPLE.
    let out = run(r#"
echo mb_convert_case("ǆungla ǉa ﬁsh ßa ŉx", MB_CASE_TITLE), '|', mb_convert_case("ǆa ﬁ ß", MB_CASE_TITLE_SIMPLE), '|', mb_ucfirst("ǆa"), mb_ucfirst("ﬁa"), "\n";
"#);
    assert_eq!(out, "ǅungla ǈa Fish Ssa ʼNx|ǅa ﬁ ß|ǅaFia\n");
}

#[test]
fn date_time_zone_conversion_errors() {
    // timezone_convert_datetimezone: unknown abbreviation / offset >= 24h set
    // the error (constructors throw it); abbreviations and offsets convert.
    let out = run(r#"
$w = (new DateTime('2012-01-01 00:00:00 WEST'))->getTimezone();
$big = (new DateTime('2012-01-01 00:00:00 +24:00'))->getTimezone();
foreach ([$w, $big, new DateTimeZone('CET'), new DateTimeZone('-05:30')] as $z) {
  $f = datefmt_create('en', 0, 0, $z); echo $f === null ? intl_get_error_message() : $f->getTimeZoneId(), "\n";
  $c = new IntlGregorianCalendar(); var_dump($c->setTimeZone($z)); echo $c->getErrorMessage(), ' ', $c->getTimeZone()->getID(), "\n";
  try { new IntlGregorianCalendar($z); } catch (IntlException $e) { echo $e->getMessage(), "\n"; }
}
"#);
    assert_eq!(out, r#"datefmt_create(): time zone id 'WEST' extracted from ext/date DateTimeZone not recognized: U_ILLEGAL_ARGUMENT_ERROR
bool(false)
IntlCalendar::setTimeZone(): time zone id 'WEST' extracted from ext/date DateTimeZone not recognized: U_ILLEGAL_ARGUMENT_ERROR UTC
IntlGregorianCalendar::__construct(): time zone id 'WEST' extracted from ext/date DateTimeZone not recognized
datefmt_create(): object has an time zone offset that's too large: U_ILLEGAL_ARGUMENT_ERROR
bool(false)
IntlCalendar::setTimeZone(): object has an time zone offset that's too large: U_ILLEGAL_ARGUMENT_ERROR UTC
IntlGregorianCalendar::__construct(): object has an time zone offset that's too large
CET
bool(true)
U_ZERO_ERROR CET
GMT-05:30
bool(true)
U_ZERO_ERROR GMT-05:30
"#);
}

#[test]
fn date_formatter_pattern_needs_pattern_time_type() {
    let out = run(r#"
try { new IntlDateFormatter('en', IntlDateFormatter::PATTERN, 0, 'UTC'); } catch (IntlException $e) { echo $e->getMessage(), "\n"; }
"#);
    assert_eq!(out, "IntlDateFormatter::__construct(): datefmt_create: time format must be IntlDateFormatter::PATTERN if date format is IntlDateFormatter::PATTERN\n");
}

#[test]
fn mb_title_loop_and_wide_encodings() {
    // php_unicode.c's title loop (case-ignorable marks keep the word, final
    // sigma, substitute for bad bytes); glibc iconv BOM/byte-order rules and
    // mbstring's BOM-aware generic UTF-16/UTF-32 and BMP-only UCS-2.
    let out = run(r#"
echo mb_convert_case("e\u{0301}clair o'neil ΣΑΣ ΟΔΟΣ ab1c", MB_CASE_TITLE), '|', mb_convert_case("İstanbul", MB_CASE_TITLE_SIMPLE), '|', mb_convert_case("ab\xFFcd", MB_CASE_TITLE), "\n";
foreach (['UTF-16', 'UTF-32', 'UCS-2', 'UCS-4', 'UTF-32LE'] as $e) echo $e, ' ', bin2hex(iconv('UTF-8', $e, 'aé')), ' ', bin2hex(mb_convert_encoding('a😀', $e, 'UTF-8')), "\n";
echo bin2hex(iconv('UTF-32', 'UTF-8', "\xff\xfe\x00\x00\x61\x00\x00\x00")), ' ', bin2hex(mb_convert_encoding("\x00\x00\xfe\xff\x00\x00\x00\x61", 'UTF-8', 'UTF-32')), ' ', bin2hex(mb_convert_encoding("\xff\xfe\x61\x00", 'UTF-8', 'UTF-16')), ' ', bin2hex(mb_convert_encoding("\x00\x00\xD8\x00", 'UTF-8', 'UTF-32BE')), "\n";
var_dump(@iconv('UTF-32', 'UTF-8', "\x00\x00\x00\x61"), mb_check_encoding("\x00\x11\x00\x00", 'UTF-32BE'));
echo bin2hex(mb_convert_encoding('a😀é', 'UCS-2LE', 'UTF-8')), ' ', mb_convert_encoding("\x00\x61\x00\xe9", 'UTF-8', 'UCS-2'), "\n";
"#);
    assert_eq!(out, r#"Éclair O'neil Σας Οδος Ab1C|İstanbul|Ab?cd
UTF-16 fffe6100e900 0061d83dde00
UTF-32 fffe000061000000e9000000 000000610001f600
UCS-2 6100e900 0061003f
UCS-4 00000061000000e9 000000610001f600
UTF-32LE 61000000e9000000 6100000000f60100
61 61 61 3f
bool(false)
bool(false)
61003f00e900 aé
"#);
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
