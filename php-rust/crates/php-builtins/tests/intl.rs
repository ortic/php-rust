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
