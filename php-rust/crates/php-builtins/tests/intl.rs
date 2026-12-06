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
