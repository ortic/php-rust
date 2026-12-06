// ============================== ext/intl ==============================
// NumberFormatter, Collator and Locale (+ numfmt_*/collator_*/locale_*) over
// the system ICU (php-builtins intl.rs → php_types::icuio: the same ICU the
// oracle's intl links, so output bytes are identical). The native object
// lives in a host table addressed by $__h (freed by __destruct). Error model
// of ext/intl: every call resets the global error (intl_get_error_*) and,
// except getErrorCode/getErrorMessage, the object's; a failure sets both to
// "<fn>(): <text>" + the ICU code. The `__*` helper methods take the calling
// function's name so the procedural twins report under their own name.
// Not modelled yet: MessageFormatter, IntlChar, IntlCalendar/IntlTimeZone
// (and the IntlDateFormatter methods that return them), BreakIterator,
// Spoofchecker, ResourceBundle.

class IntlException extends Exception {}

class NumberFormatter {
    const PATTERN_DECIMAL = 0; const DECIMAL = 1; const DECIMAL_COMPACT_SHORT = 14;
    const DECIMAL_COMPACT_LONG = 15; const CURRENCY = 2; const PERCENT = 3; const SCIENTIFIC = 4;
    const SPELLOUT = 5; const ORDINAL = 6; const DURATION = 7; const PATTERN_RULEBASED = 9;
    const IGNORE = 0; const CURRENCY_ISO = 10; const CURRENCY_PLURAL = 11;
    const CURRENCY_ACCOUNTING = 12; const CASH_CURRENCY = 13; const CURRENCY_STANDARD = 16;
    const DEFAULT_STYLE = 1;
    const ROUND_CEILING = 0; const ROUND_FLOOR = 1; const ROUND_DOWN = 2; const ROUND_UP = 3;
    const ROUND_TOWARD_ZERO = 2; const ROUND_AWAY_FROM_ZERO = 3; const ROUND_HALFEVEN = 4;
    const ROUND_HALFODD = 8; const ROUND_HALFDOWN = 5; const ROUND_HALFUP = 6;
    const PAD_BEFORE_PREFIX = 0; const PAD_AFTER_PREFIX = 1; const PAD_BEFORE_SUFFIX = 2;
    const PAD_AFTER_SUFFIX = 3;
    const PARSE_INT_ONLY = 0; const GROUPING_USED = 1; const DECIMAL_ALWAYS_SHOWN = 2;
    const MAX_INTEGER_DIGITS = 3; const MIN_INTEGER_DIGITS = 4; const INTEGER_DIGITS = 5;
    const MAX_FRACTION_DIGITS = 6; const MIN_FRACTION_DIGITS = 7; const FRACTION_DIGITS = 8;
    const MULTIPLIER = 9; const GROUPING_SIZE = 10; const ROUNDING_MODE = 11;
    const ROUNDING_INCREMENT = 12; const FORMAT_WIDTH = 13; const PADDING_POSITION = 14;
    const SECONDARY_GROUPING_SIZE = 15; const SIGNIFICANT_DIGITS_USED = 16;
    const MIN_SIGNIFICANT_DIGITS = 17; const MAX_SIGNIFICANT_DIGITS = 18; const LENIENT_PARSE = 19;
    const POSITIVE_PREFIX = 0; const POSITIVE_SUFFIX = 1; const NEGATIVE_PREFIX = 2;
    const NEGATIVE_SUFFIX = 3; const PADDING_CHARACTER = 4; const CURRENCY_CODE = 5;
    const DEFAULT_RULESET = 6; const PUBLIC_RULESETS = 7;
    const DECIMAL_SEPARATOR_SYMBOL = 0; const GROUPING_SEPARATOR_SYMBOL = 1;
    const PATTERN_SEPARATOR_SYMBOL = 2; const PERCENT_SYMBOL = 3; const ZERO_DIGIT_SYMBOL = 4;
    const DIGIT_SYMBOL = 5; const MINUS_SIGN_SYMBOL = 6; const PLUS_SIGN_SYMBOL = 7;
    const CURRENCY_SYMBOL = 8; const INTL_CURRENCY_SYMBOL = 9; const MONETARY_SEPARATOR_SYMBOL = 10;
    const EXPONENTIAL_SYMBOL = 11; const PERMILL_SYMBOL = 12; const PAD_ESCAPE_SYMBOL = 13;
    const INFINITY_SYMBOL = 14; const NAN_SYMBOL = 15; const SIGNIFICANT_DIGIT_SYMBOL = 16;
    const MONETARY_GROUPING_SEPARATOR_SYMBOL = 17;
    const TYPE_DEFAULT = 0; const TYPE_INT32 = 1; const TYPE_INT64 = 2; const TYPE_DOUBLE = 3;
    const TYPE_CURRENCY = 4;

    private $__h = 0;
    private $__ec = 0;
    private $__em = '';
    // Set by create()/numfmt_create(): open quietly under that name.
    private static $__quiet = null;

    public function __construct(string $locale, int $style, ?string $pattern = null) {
        $fn = self::$__quiet ?? 'NumberFormatter::__construct';
        $quiet = self::$__quiet !== null;
        self::$__quiet = null;
        __intl_err(0, '');
        if ($locale !== '' && (strlen($locale) > INTL_MAX_LOCALE_LEN || __intl_loc_iso3($locale) === '')) {
            throw new ValueError($fn . '(): Argument #1 ($locale) "' . $locale . '" is invalid');
        }
        $this->__h = __numfmt_open($locale === '' ? Locale::__default() : $locale, $style, $pattern);
        $st = __intl_status();
        if ($this->__h === 0) {
            $msg = ($pattern !== null && $st === U_INVALID_CHAR_FOUND)
                ? 'error converting pattern to UTF-16' : 'number formatter creation failed';
            __intl_err($st, $fn . '(): ' . $msg);
            if (!$quiet) { throw new IntlException($fn . '(): ' . $msg); }
            return;
        }
        $this->__ec = $st;
        if ($st !== 0) { __intl_err($st, ''); }
    }
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    public function __clone() {
        $h = __intl_clone($this->__h);
        $this->__h = $h;
        if ($h === 0) { throw new Error('Cannot clone object of class NumberFormatter'); }
    }
    public static function create(string $locale, int $style, ?string $pattern = null): ?NumberFormatter {
        return self::__create('NumberFormatter::create', $locale, $style, $pattern);
    }
    public static function __create($fn, $locale, $style, $pattern) {
        self::$__quiet = $fn;
        $f = new NumberFormatter($locale, $style, $pattern);
        return $f->__h === 0 ? null : $f;
    }

    public function __reset() { $this->__ec = 0; $this->__em = ''; __intl_err(0, ''); }
    public function __fail($fn, $msg, $code = null) {
        $this->__ec = $code ?? __intl_status();
        $this->__em = $fn . '(): ' . $msg;
        __intl_err($this->__ec, $this->__em);
        return false;
    }

    public function format(int|float $num, int $type = self::TYPE_DEFAULT): string|false {
        return $this->__format('NumberFormatter::format', $num, $type);
    }
    public function __format($fn, $num, $type) {
        $this->__reset();
        if ($type === self::TYPE_DEFAULT) {
            $type = is_int($num) ? self::TYPE_INT64 : self::TYPE_DOUBLE;
        } elseif ($type === self::TYPE_CURRENCY) {
            throw new ValueError($fn . '(): Argument #' . ($fn[0] === 'n' && $fn[1] === 'u' ? 3 : 2) . ' ($type) cannot be NumberFormatter::TYPE_CURRENCY constant, use NumberFormatter::formatCurrency() method instead');
        } elseif ($type < 1 || $type > 3) {
            throw new ValueError($fn . '(): Argument #' . ($fn[0] === 'n' && $fn[1] === 'u' ? 3 : 2) . ' ($type) must be a NumberFormatter::TYPE_* constant');
        }
        $r = __numfmt_format($this->__h, $type, $num);
        return $r === false ? $this->__fail($fn, 'Number formatting failed') : $r;
    }
    public function formatCurrency(float $amount, string $currency): string|false {
        return $this->__formatCurrency('NumberFormatter::formatCurrency', $amount, $currency);
    }
    public function __formatCurrency($fn, $amount, $currency) {
        $this->__reset();
        $r = __numfmt_format_cur($this->__h, $amount, $currency);
        return $r === false ? $this->__fail($fn, 'Number formatting failed') : $r;
    }
    public function parse(string $string, int $type = self::TYPE_DOUBLE, &$offset = null): int|float|false {
        return $this->__parse('NumberFormatter::parse', $string, $type, $offset, func_num_args() > 2);
    }
    public function __parse($fn, $string, $type, &$offset, $hasOffset) {
        $this->__reset();
        if ($type < 1 || $type > 3) {
            throw new ValueError($fn . '(): Argument #' . ($fn[0] === 'n' && $fn[1] === 'u' ? 3 : 2) . ' ($type) must be a NumberFormatter::TYPE_* constant');
        }
        $r = __numfmt_parse($this->__h, $type, $string, $hasOffset ? (int)$offset : 0);
        if ($hasOffset) { $offset = __intl_pos(); }
        return $r === false ? $this->__fail($fn, 'Number parsing failed') : $r;
    }
    public function parseCurrency(string $string, &$currency, &$offset = null): float|false {
        return $this->__parseCurrency('NumberFormatter::parseCurrency', $string, $currency, $offset, func_num_args() > 2);
    }
    public function __parseCurrency($fn, $string, &$currency, &$offset, $hasOffset) {
        $this->__reset();
        $r = __numfmt_parse_cur($this->__h, $string, $hasOffset ? (int)$offset : 0);
        if ($hasOffset) { $offset = __intl_pos(); }
        if ($r === false) { return $this->__fail($fn, 'Number parsing failed'); }
        $currency = __intl_str();
        return $r;
    }

    public function getAttribute(int $attribute): int|float|false {
        return $this->__getAttribute('NumberFormatter::getAttribute', $attribute);
    }
    public function __getAttribute($fn, $attribute) {
        $this->__reset();
        if ($attribute < 0 || $attribute > 19) { return $this->__fail($fn, 'Error getting attribute value', U_UNSUPPORTED_ERROR); }
        $r = __numfmt_attr($this->__h, $attribute, $attribute === self::ROUNDING_INCREMENT);
        if ($r === -1 || $r === -1.0) { return $this->__fail($fn, 'Error getting attribute value', U_UNSUPPORTED_ERROR); }
        return $r;
    }
    public function setAttribute(int $attribute, int|float $value): bool {
        return $this->__setAttribute('NumberFormatter::setAttribute', $attribute, $value);
    }
    public function __setAttribute($fn, $attribute, $value) {
        $this->__reset();
        if ($attribute < 0 || $attribute > 19) { return $this->__fail($fn, 'Error setting attribute value', U_UNSUPPORTED_ERROR); }
        __numfmt_set_attr($this->__h, $attribute, $attribute === self::ROUNDING_INCREMENT ? (float)$value : (int)$value);
        return true;
    }
    public function getTextAttribute(int $attribute): string|false {
        return $this->__getText('NumberFormatter::getTextAttribute', 0, $attribute, 'Error getting attribute value');
    }
    public function setTextAttribute(int $attribute, string $value): bool {
        return $this->__setText('NumberFormatter::setTextAttribute', 0, $attribute, $value, 'Error setting text attribute');
    }
    public function getSymbol(int $symbol): string|false {
        return $this->__getText('NumberFormatter::getSymbol', 1, $symbol, 'Error getting symbol value');
    }
    public function setSymbol(int $symbol, string $value): bool {
        return $this->__setText('NumberFormatter::setSymbol', 1, $symbol, $value, 'Error setting symbol value');
    }
    public function getPattern(): string|false {
        return $this->__getText('NumberFormatter::getPattern', 2, 0, 'Error getting formatter pattern');
    }
    public function setPattern(string $pattern): bool {
        return $this->__setText('NumberFormatter::setPattern', 2, 0, $pattern, 'Error setting pattern value');
    }
    public function __getText($fn, $kind, $tag, $msg) {
        $this->__reset();
        // ext/intl range-checks symbols itself: false with only the global error.
        if ($kind === 1 && ($tag < 0 || $tag >= 28)) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): invalid symbol value');
            return false;
        }
        $r = __numfmt_text($this->__h, $kind, $tag);
        return $r === false ? $this->__fail($fn, $msg) : $r;
    }
    public function __setText($fn, $kind, $tag, $value, $msg) {
        $this->__reset();
        if ($kind === 1 && ($tag < 0 || $tag >= 28)) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): invalid symbol value');
            return false;
        }
        if (!mb_check_encoding($value, 'UTF-8')) {
            $what = $kind === 2 ? 'pattern' : ($kind === 1 ? 'symbol' : 'attribute value');
            return $this->__fail($fn, 'Error converting ' . $what . ' to UTF-16', U_INVALID_CHAR_FOUND);
        }
        return __numfmt_set_text($this->__h, $kind, $tag, $value) === false ? $this->__fail($fn, $msg) : true;
    }
    public function getLocale(int $type = ULOC_ACTUAL_LOCALE): string|false {
        return $this->__getLocale('NumberFormatter::getLocale', $type);
    }
    public function __getLocale($fn, $type) {
        $this->__reset();
        $r = __intl_obj_locale($this->__h, $type);
        return $r === false ? $this->__fail($fn, 'Error getting locale') : $r;
    }
    public function getErrorCode(): int { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

function numfmt_create(string $locale, int $style, ?string $pattern = null): ?NumberFormatter {
    return NumberFormatter::__create('numfmt_create', $locale, $style, $pattern);
}
function numfmt_format(NumberFormatter $formatter, int|float $num, int $type = NumberFormatter::TYPE_DEFAULT): string|false {
    return $formatter->__format('numfmt_format', $num, $type);
}
function numfmt_format_currency(NumberFormatter $formatter, float $amount, string $currency): string|false {
    return $formatter->__formatCurrency('numfmt_format_currency', $amount, $currency);
}
function numfmt_parse(NumberFormatter $formatter, string $string, int $type = NumberFormatter::TYPE_DOUBLE, &$offset = null): int|float|false {
    return $formatter->__parse('numfmt_parse', $string, $type, $offset, func_num_args() > 3);
}
function numfmt_parse_currency(NumberFormatter $formatter, string $string, &$currency, &$offset = null): float|false {
    return $formatter->__parseCurrency('numfmt_parse_currency', $string, $currency, $offset, func_num_args() > 3);
}
function numfmt_get_attribute(NumberFormatter $formatter, int $attribute): int|float|false {
    return $formatter->__getAttribute('numfmt_get_attribute', $attribute);
}
function numfmt_set_attribute(NumberFormatter $formatter, int $attribute, int|float $value): bool {
    return $formatter->__setAttribute('numfmt_set_attribute', $attribute, $value);
}
function numfmt_get_text_attribute(NumberFormatter $formatter, int $attribute): string|false {
    return $formatter->__getText('numfmt_get_text_attribute', 0, $attribute, 'Error getting attribute value');
}
function numfmt_set_text_attribute(NumberFormatter $formatter, int $attribute, string $value): bool {
    return $formatter->__setText('numfmt_set_text_attribute', 0, $attribute, $value, 'Error setting text attribute');
}
function numfmt_get_symbol(NumberFormatter $formatter, int $symbol): string|false {
    return $formatter->__getText('numfmt_get_symbol', 1, $symbol, 'Error getting symbol value');
}
function numfmt_set_symbol(NumberFormatter $formatter, int $symbol, string $value): bool {
    return $formatter->__setText('numfmt_set_symbol', 1, $symbol, $value, 'Error setting symbol value');
}
function numfmt_get_pattern(NumberFormatter $formatter): string|false {
    return $formatter->__getText('numfmt_get_pattern', 2, 0, 'Error getting formatter pattern');
}
function numfmt_set_pattern(NumberFormatter $formatter, string $pattern): bool {
    return $formatter->__setText('numfmt_set_pattern', 2, 0, $pattern, 'Error setting pattern value');
}
function numfmt_get_locale(NumberFormatter $formatter, int $type = ULOC_ACTUAL_LOCALE): string|false {
    return $formatter->__getLocale('numfmt_get_locale', $type);
}
function numfmt_get_error_code(NumberFormatter $formatter): int { return $formatter->getErrorCode(); }
function numfmt_get_error_message(NumberFormatter $formatter): string { return $formatter->getErrorMessage(); }

class Collator {
    const DEFAULT_VALUE = -1; const PRIMARY = 0; const SECONDARY = 1; const TERTIARY = 2;
    const DEFAULT_STRENGTH = 2; const QUATERNARY = 3; const IDENTICAL = 15;
    const OFF = 16; const ON = 17; const SHIFTED = 20; const NON_IGNORABLE = 21;
    const LOWER_FIRST = 24; const UPPER_FIRST = 25;
    const FRENCH_COLLATION = 0; const ALTERNATE_HANDLING = 1; const CASE_FIRST = 2;
    const CASE_LEVEL = 3; const NORMALIZATION_MODE = 4; const STRENGTH = 5;
    const HIRAGANA_QUATERNARY_MODE = 6; const NUMERIC_COLLATION = 7;
    const SORT_REGULAR = 0; const SORT_STRING = 1; const SORT_NUMERIC = 2;

    private $__h = 0;
    private $__ec = 0;
    private $__em = '';
    private static $__quiet = null;

    public function __construct(string $locale) {
        $fn = self::$__quiet ?? 'Collator::__construct';
        $quiet = self::$__quiet !== null;
        self::$__quiet = null;
        __intl_err(0, '');
        $this->__h = __coll_open($locale === '' ? Locale::__default() : $locale);
        $st = __intl_status();
        if ($this->__h === 0) {
            __intl_err($st, $fn . '(): unable to open ICU collator');
            if (!$quiet) { throw new IntlException($fn . '(): unable to open ICU collator'); }
            return;
        }
        $this->__ec = $st;
        if ($st !== 0) { __intl_err($st, ''); }
    }
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    // The copy shares $__h until here: drop it first or its destructor frees
    // the original's collator.
    public function __clone() { $this->__h = 0; throw new Error('Trying to clone an uncloneable object of class Collator'); }
    public static function create(string $locale): ?Collator { return self::__create('Collator::create', $locale); }
    public static function __create($fn, $locale) {
        self::$__quiet = $fn;
        $c = new Collator($locale);
        return $c->__h === 0 ? null : $c;
    }
    public function __reset() { $this->__ec = 0; $this->__em = ''; __intl_err(0, ''); }
    public function __fail($fn, $msg, $code = null) {
        $this->__ec = $code ?? __intl_status();
        $this->__em = $fn . '(): ' . $msg;
        __intl_err($this->__ec, $this->__em);
        return false;
    }

    public function compare(string $string1, string $string2): int|false {
        return $this->__compare('Collator::compare', $string1, $string2);
    }
    public function __compare($fn, $a, $b) {
        $this->__reset();
        $r = __coll_cmp($this->__h, $a, $b);
        if ($r === false) {
            return $this->__fail($fn, 'Error converting ' . (__intl_pos() === 1 ? 'first' : 'second') . ' argument to UTF-16');
        }
        return $r;
    }
    // collator_sort.c: SORT_REGULAR compares two numeric strings as numbers and
    // other string pairs by collation; SORT_STRING collates everything as
    // strings; SORT_NUMERIC compares as numbers.
    public function __cmpNumeric($a, $b) {
        return (is_numeric($a) ? $a + 0 : (float)$a) <=> (is_numeric($b) ? $b + 0 : (float)$b);
    }
    public function __cmpString($a, $b) { return (int)__coll_cmp($this->__h, (string)$a, (string)$b); }
    public function __cmpRegular($a, $b) {
        if (is_string($a) && is_string($b)) {
            if (is_numeric($a) && is_numeric($b)) { return $a <=> $b; }
            return (int)__coll_cmp($this->__h, $a, $b);
        }
        if (is_string($a) || is_string($b)) { return (int)__coll_cmp($this->__h, (string)$a, (string)$b); }
        return $a <=> $b;
    }
    public function __cmpKey($a, $b) { return strcmp($a[0], $b[0]); }
    // (Method callables, not closures: prelude methods cannot own closures.)
    public function __cmpFor($flags) {
        return [$this, $flags === self::SORT_NUMERIC ? '__cmpNumeric' : ($flags === self::SORT_STRING ? '__cmpString' : '__cmpRegular')];
    }
    public function sort(array &$array, int $flags = self::SORT_REGULAR): bool {
        $this->__reset();
        usort($array, $this->__cmpFor($flags));
        return true;
    }
    public function asort(array &$array, int $flags = self::SORT_REGULAR): bool {
        $this->__reset();
        uasort($array, $this->__cmpFor($flags));
        return true;
    }
    public function sortWithSortKeys(array &$array): bool {
        $this->__reset();
        $keys = [];
        foreach ($array as $v) { $keys[] = [(string)__coll_sortkey($this->__h, (string)$v), $v]; }
        usort($keys, [$this, '__cmpKey']);
        $array = array_column($keys, 1);
        return true;
    }
    public function getSortKey(string $string): string|false {
        return $this->__getSortKey('Collator::getSortKey', $string);
    }
    public function __getSortKey($fn, $s) {
        $this->__reset();
        $r = __coll_sortkey($this->__h, $s);
        return $r === false ? $this->__fail($fn, 'Error converting first argument to UTF-16') : $r;
    }
    public function getAttribute(int $attribute): int|false {
        return $this->__getAttribute('Collator::getAttribute', $attribute);
    }
    public function __getAttribute($fn, $attribute) {
        $this->__reset();
        $r = __coll_attr($this->__h, $attribute);
        return $r === false ? $this->__fail($fn, 'Error getting attribute value') : $r;
    }
    public function setAttribute(int $attribute, int $value): bool {
        return $this->__setAttribute('Collator::setAttribute', $attribute, $value);
    }
    public function __setAttribute($fn, $attribute, $value) {
        $this->__reset();
        return __coll_set_attr($this->__h, $attribute, $value) === false ? $this->__fail($fn, 'Error setting attribute value') : true;
    }
    public function getStrength(): int { $this->__reset(); return __coll_attr($this->__h, -1); }
    public function setStrength(int $strength): bool { $this->__reset(); __coll_set_attr($this->__h, -1, $strength); return true; }
    public function getLocale(int $type): string|false {
        return $this->__getLocale('Collator::getLocale', $type);
    }
    public function __getLocale($fn, $type) {
        $this->__reset();
        $r = __intl_obj_locale($this->__h, $type);
        return $r === false ? $this->__fail($fn, 'Error getting locale by type') : $r;
    }
    public function getErrorCode(): int|false { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string|false {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

function collator_create(string $locale): ?Collator { return Collator::__create('collator_create', $locale); }
function collator_compare(Collator $object, string $string1, string $string2): int|false {
    return $object->__compare('collator_compare', $string1, $string2);
}
function collator_sort(Collator $object, array &$array, int $flags = Collator::SORT_REGULAR): bool { return $object->sort($array, $flags); }
function collator_asort(Collator $object, array &$array, int $flags = Collator::SORT_REGULAR): bool { return $object->asort($array, $flags); }
function collator_sort_with_sort_keys(Collator $object, array &$array): bool { return $object->sortWithSortKeys($array); }
function collator_get_sort_key(Collator $object, string $string): string|false { return $object->__getSortKey('collator_get_sort_key', $string); }
function collator_get_attribute(Collator $object, int $attribute): int|false { return $object->__getAttribute('collator_get_attribute', $attribute); }
function collator_set_attribute(Collator $object, int $attribute, int $value): bool { return $object->__setAttribute('collator_set_attribute', $attribute, $value); }
function collator_get_strength(Collator $object): int { return $object->getStrength(); }
function collator_set_strength(Collator $object, int $strength): bool { return $object->setStrength($strength); }
function collator_get_locale(Collator $object, int $type): string|false { return $object->__getLocale('collator_get_locale', $type); }
function collator_get_error_code(Collator $object): int|false { return $object->getErrorCode(); }
function collator_get_error_message(Collator $object): string|false { return $object->getErrorMessage(); }

class Locale {
    const ACTUAL_LOCALE = 0; const VALID_LOCALE = 1; const DEFAULT_LOCALE = null;
    const LANG_TAG = 'language'; const EXTLANG_TAG = 'extlang'; const SCRIPT_TAG = 'script';
    const REGION_TAG = 'region'; const VARIANT_TAG = 'variant';
    const GRANDFATHERED_LANG_TAG = 'grandfathered'; const PRIVATE_TAG = 'private';

    // intl_locale_get_default: the intl.default_locale INI, else ICU's default.
    public static function __default() {
        $l = ini_get('intl.default_locale');
        return ($l === false || $l === '') ? __intl_locale_default() : $l;
    }
    public static function getDefault(): string { __intl_err(0, ''); return self::__default(); }
    public static function setDefault(string $locale): bool {
        __intl_err(0, '');
        ini_set('intl.default_locale', $locale);
        return true;
    }
    public static function __part($locale, $part) {
        __intl_err(0, '');
        $r = __intl_loc_part($locale === '' ? self::__default() : $locale, $part);
        return $r === false ? null : $r;
    }
    public static function canonicalize(string $locale): ?string { return self::__part($locale, 0); }
    public static function getPrimaryLanguage(string $locale): ?string { return self::__part($locale, 1); }
    public static function getScript(string $locale): ?string { return self::__part($locale, 2); }
    public static function getRegion(string $locale): ?string { return self::__part($locale, 3); }
    public static function __disp($locale, $displayLocale, $part) {
        __intl_err(0, '');
        $in = ($displayLocale === null || $displayLocale === '') ? self::__default() : $displayLocale;
        return __intl_loc_disp($locale === '' ? self::__default() : $locale, $in, $part);
    }
    public static function getDisplayName(string $locale, ?string $displayLocale = null): string|false { return self::__disp($locale, $displayLocale, 0); }
    public static function getDisplayLanguage(string $locale, ?string $displayLocale = null): string|false { return self::__disp($locale, $displayLocale, 1); }
    public static function getDisplayScript(string $locale, ?string $displayLocale = null): string|false { return self::__disp($locale, $displayLocale, 2); }
    public static function getDisplayRegion(string $locale, ?string $displayLocale = null): string|false { return self::__disp($locale, $displayLocale, 3); }
    public static function getDisplayVariant(string $locale, ?string $displayLocale = null): string|false { return self::__disp($locale, $displayLocale, 4); }
    public static function parseLocale(string $locale): ?array {
        __intl_err(0, '');
        $out = [];
        foreach ([1 => 'language', 2 => 'script', 3 => 'region'] as $p => $k) {
            $v = __intl_loc_part($locale, $p);
            if ($v !== false && $v !== '') { $out[$k] = $v; }
        }
        foreach (self::__variants($locale) as $i => $v) { $out['variant' . $i] = $v; }
        foreach (self::__private($locale) as $i => $v) { $out['private' . $i] = $v; }
        return $out;
    }
    // The variant subtags, up to a private-use singleton ("x").
    public static function __variants($locale) {
        $out = [];
        $var = __intl_loc_part($locale, 4);
        if ($var === false || $var === '') { return $out; }
        foreach (preg_split('/[-_]/', $var) as $v) {
            if ($v === '') { continue; }
            if (strcasecmp($v, 'x') === 0) { break; }
            $out[] = $v;
        }
        return $out;
    }
    // The subtags after the private-use singleton of the raw tag.
    public static function __private($locale) {
        if (!preg_match('/(?:^|[-_])[xX][-_](.*)$/', $locale, $m)) { return []; }
        return array_values(array_filter(preg_split('/[-_]/', $m[1]), 'strlen'));
    }
    public static function getAllVariants(string $locale): ?array {
        __intl_err(0, '');
        return self::__variants($locale === '' ? self::__default() : $locale);
    }
    // uloc keywords: "@k=v;k2=v2", names lowercased and sorted like ICU's
    // enumeration; null when the locale has none.
    public static function getKeywords(string $locale): array|false|null {
        __intl_err(0, '');
        if ($locale === '') { $locale = self::__default(); }
        $at = strpos($locale, '@');
        if ($at === false) { return null; }
        $out = [];
        foreach (explode(';', substr($locale, $at + 1)) as $kv) {
            $eq = strpos($kv, '=');
            if ($eq === false) { continue; }
            $k = strtolower(trim(substr($kv, 0, $eq)));
            $v = trim(substr($kv, $eq + 1));
            if ($k !== '' && $v !== '') { $out[$k] = $v; }
        }
        if ($out === []) { return null; }
        ksort($out, SORT_STRING);
        return $out;
    }
    public static function composeLocale(array $subtags): string|false {
        return self::__compose('Locale::composeLocale', $subtags);
    }
    // locale_methods.c: language, extlang*, script, region, variant*, private*
    // (each either the bare key — string or array — or key0..keyN).
    public static function __compose($fn, $subtags) {
        __intl_err(0, '');
        if (isset($subtags['grandfathered']) && is_string($subtags['grandfathered'])) {
            return $subtags['grandfathered'];
        }
        if (!isset($subtags['language']) || !is_string($subtags['language'])) {
            throw new ValueError($fn . '(): Argument #1 ($subtags) must contain a "language" key');
        }
        $out = $subtags['language'];
        foreach (['extlang' => 3, 'script' => 1, 'region' => 1, 'variant' => 15, 'private' => 15] as $k => $max) {
            $vals = [];
            if (isset($subtags[$k])) {
                $vals = is_array($subtags[$k]) ? array_values($subtags[$k]) : [$subtags[$k]];
            } elseif ($max > 1) {
                for ($i = 0; $i < $max; $i++) {
                    if (isset($subtags[$k . $i])) { $vals[] = $subtags[$k . $i]; }
                }
            }
            if ($vals !== [] && $k === 'private') { $out .= '_x'; }
            foreach ($vals as $v) { $out .= '_' . $v; }
        }
        return $out;
    }
    public static function isRightToLeft(string $locale): bool {
        __intl_err(0, '');
        return __intl_loc_rtl($locale === '' ? self::__default() : $locale);
    }
    public static function acceptFromHttp(string $header): string|false {
        __intl_err(0, '');
        return __intl_accept($header);
    }
    // lowercase + '-' → '_' (strToMatch).
    public static function __match($s) { return str_replace('-', '_', strtolower($s)); }
    public static function __cano($s) {
        $c = __intl_loc_part($s, 0);
        return $c === false ? $s : $c;
    }
    // getStrrtokenPos: the separator before the last subtag, skipping back
    // over a singleton ("x", "u"); -1 when nothing is left to strip.
    public static function __cut($s, $pos) {
        for ($i = $pos - 1; $i >= 0; $i--) {
            if ($s[$i] === '_' || $s[$i] === '-') {
                $r = ($i >= 2 && ($s[$i - 2] === '_' || $s[$i - 2] === '-')) ? $i - 2 : $i;
                return $r < 1 ? -1 : $r;
            }
        }
        return -1;
    }
    public static function lookup(array $languageTag, string $locale, bool $canonicalize = false, ?string $defaultLocale = null): ?string {
        __intl_err(0, '');
        if ($locale === '') { $locale = self::__default(); }
        $tags = [];
        foreach ($languageTag as $t) {
            $t = (string)$t;
            $tags[] = [self::__match($canonicalize ? self::__cano($t) : $t), $t];
        }
        $range = self::__match($canonicalize ? self::__cano($locale) : $locale);
        $pos = strlen($range);
        while ($pos > 0) {
            foreach ($tags as [$m, $orig]) {
                if (strlen($m) === $pos && strncmp($range, $m, $pos) === 0) {
                    return $canonicalize ? $m : $orig;
                }
            }
            $pos = self::__cut($range, $pos);
        }
        return $defaultLocale ?? '';
    }
    public static function filterMatches(string $languageTag, string $locale, bool $canonicalize = false): ?bool {
        __intl_err(0, '');
        if ($locale === '') { $locale = self::__default(); }
        if ($locale === '*') { return true; }
        $tag = self::__match($canonicalize ? self::__cano($languageTag) : $languageTag);
        $range = self::__match($canonicalize ? self::__cano($locale) : $locale);
        if ($range === '' || strncmp($tag, $range, strlen($range)) !== 0) { return false; }
        $next = substr($tag, strlen($range), 1);
        return $next === '' || $next === '_' || $next === '@' || $next === ';';
    }
}

function locale_get_default(): string { return Locale::getDefault(); }
function locale_set_default(string $locale): bool { return Locale::setDefault($locale); }
function locale_canonicalize(string $locale): ?string { return Locale::canonicalize($locale); }
function locale_get_primary_language(string $locale): ?string { return Locale::getPrimaryLanguage($locale); }
function locale_get_script(string $locale): ?string { return Locale::getScript($locale); }
function locale_get_region(string $locale): ?string { return Locale::getRegion($locale); }
function locale_get_display_name(string $locale, ?string $displayLocale = null): string|false { return Locale::getDisplayName($locale, $displayLocale); }
function locale_get_display_language(string $locale, ?string $displayLocale = null): string|false { return Locale::getDisplayLanguage($locale, $displayLocale); }
function locale_get_display_script(string $locale, ?string $displayLocale = null): string|false { return Locale::getDisplayScript($locale, $displayLocale); }
function locale_get_display_region(string $locale, ?string $displayLocale = null): string|false { return Locale::getDisplayRegion($locale, $displayLocale); }
function locale_get_display_variant(string $locale, ?string $displayLocale = null): string|false { return Locale::getDisplayVariant($locale, $displayLocale); }
function locale_parse(string $locale): ?array { return Locale::parseLocale($locale); }
function locale_get_all_variants(string $locale): ?array { return Locale::getAllVariants($locale); }
function locale_get_keywords(string $locale): array|false|null { return Locale::getKeywords($locale); }
function locale_compose(array $subtags): string|false { return Locale::__compose('locale_compose', $subtags); }
function locale_is_right_to_left(string $locale): bool { return Locale::isRightToLeft($locale); }
function locale_accept_from_http(string $header): string|false { return Locale::acceptFromHttp($header); }
function locale_lookup(array $languageTag, string $locale, bool $canonicalize = false, ?string $defaultLocale = null): ?string {
    return Locale::lookup($languageTag, $locale, $canonicalize, $defaultLocale);
}
function locale_filter_matches(string $languageTag, string $locale, bool $canonicalize = false): ?bool {
    return Locale::filterMatches($languageTag, $locale, $canonicalize);
}

// Transliterator: public readonly $id like ext/intl, so the native handle and
// error pair cannot be props (they would show in var_dump/print_r/casts):
// they live in a private static map keyed by spl_object_id, dropped by
// __destruct before the id can be reused. Known gap: a clone re-opens by ID,
// which fails for createFromRules() transliterators ("RulesTransPHP").
class Transliterator {
    const FORWARD = 0;
    const REVERSE = 1;
    public readonly string $id;
    private static $__n = [];

    private function __construct() {}
    public function __destruct() {
        $k = spl_object_id($this);
        if (isset(self::$__n[$k])) { __intl_free(self::$__n[$k][0]); unset(self::$__n[$k]); }
    }
    public function __clone() {
        self::$__n[spl_object_id($this)] = [__trans_open($this->id, 0), 0, ''];
    }
    public static function __wrap($h) {
        $t = new Transliterator();
        $t->id = __trans_id($h);
        self::$__n[spl_object_id($t)] = [$h, 0, ''];
        return $t;
    }
    public function __h() { return self::$__n[spl_object_id($this)][0] ?? 0; }
    public function __reset() {
        __intl_err(0, '');
        $k = spl_object_id($this);
        if (isset(self::$__n[$k])) { self::$__n[$k][1] = 0; self::$__n[$k][2] = ''; }
    }
    public function __fail($fn, $msg, $code) {
        $k = spl_object_id($this);
        if (isset(self::$__n[$k])) { self::$__n[$k][1] = $code; self::$__n[$k][2] = $fn . '(): ' . $msg; }
        __intl_err($code, $fn . '(): ' . $msg);
        return false;
    }
    public static function __dir($fn, $direction) {
        if ($direction !== self::FORWARD && $direction !== self::REVERSE) {
            throw new ValueError($fn . '(): Argument #2 ($direction) must be either Transliterator::FORWARD or Transliterator::REVERSE');
        }
    }
    public static function create(string $id, int $direction = self::FORWARD): ?Transliterator {
        return self::__create('Transliterator::create', $id, $direction);
    }
    public static function __create($fn, $id, $direction) {
        __intl_err(0, '');
        self::__dir($fn, $direction);
        $h = __trans_open($id, $direction);
        if ($h === 0) {
            $st = __intl_status();
            __intl_err($st, $fn . '(): ' . ($st === U_INVALID_CHAR_FOUND
                ? 'String conversion of id to UTF-16 failed'
                : 'unable to open ICU transliterator with id "' . $id . '"'));
            return null;
        }
        return self::__wrap($h);
    }
    public static function createFromRules(string $rules, int $direction = self::FORWARD): ?Transliterator {
        return self::__fromRules('Transliterator::createFromRules', $rules, $direction);
    }
    public static function __fromRules($fn, $rules, $direction) {
        __intl_err(0, '');
        self::__dir($fn, $direction);
        $h = __trans_rules($rules, $direction);
        if ($h === 0) {
            $st = __intl_status();
            if ($st === U_INVALID_CHAR_FOUND) {
                $msg = 'String conversion of rules to UTF-16 failed';
            } elseif (__intl_pos() >= 0) {
                [$pre, $post] = explode("\0", __intl_str(), 2);
                $msg = 'unable to create ICU transliterator from rules (parse error at offset ' . __intl_pos()
                    . ', after "' . $pre . '", before or at "' . $post . '")';
            } else {
                $msg = 'unable to create ICU transliterator from rules';
            }
            __intl_err($st, $fn . '(): ' . $msg);
            return null;
        }
        return self::__wrap($h);
    }
    public function createInverse(): ?Transliterator { return $this->__inverse('Transliterator::createInverse'); }
    public function __inverse($fn) {
        $this->__reset();
        $h = __trans_inverse($this->__h());
        if ($h === 0) { $this->__fail($fn, 'unable to create inverse ICU transliterator', __intl_status()); return null; }
        return self::__wrap($h);
    }
    public static function listIDs(): array|false { __intl_err(0, ''); return __trans_ids(); }
    public function transliterate(string $string, int $start = 0, int $end = -1): string|false {
        return $this->__run('Transliterator::transliterate', $string, $start, $end, 0);
    }
    public function __run($fn, $string, $start, $end, $argoff) {
        $a = 2 + $argoff; $b = 3 + $argoff;
        if ($start < 0) { throw new ValueError($fn . "(): Argument #$a (\$start) must be greater than or equal to 0"); }
        if ($end < -1) { throw new ValueError($fn . "(): Argument #$b (\$end) must be greater than or equal to -1"); }
        if ($end !== -1 && $start > $end) {
            throw new ValueError($fn . "(): Argument #$a (\$start) must be less than or equal to argument #$b (\$end)");
        }
        $this->__reset();
        $r = __trans_run($this->__h(), $string, $start, $end);
        if ($r !== false) { return $r; }
        $st = __intl_status();
        if ($st === U_INVALID_CHAR_FOUND) {
            return $this->__fail($fn, 'String conversion of string to UTF-16 failed', $st);
        }
        if ($st === U_ILLEGAL_ARGUMENT_ERROR) {
            return $this->__fail($fn, 'Neither "start" nor the "end" arguments can exceed the number of UTF-16 code units (in this case, ' . __intl_pos() . ')', $st);
        }
        return $this->__fail($fn, 'transliteration failed', $st);
    }
    public function getErrorCode(): int|false { __intl_err(0, ''); return self::$__n[spl_object_id($this)][1] ?? 0; }
    public function getErrorMessage(): string|false {
        __intl_err(0, '');
        [, $c, $m] = self::$__n[spl_object_id($this)] ?? [0, 0, ''];
        return $m === '' ? intl_error_name($c) : $m . ': ' . intl_error_name($c);
    }
}

function transliterator_create(string $id, int $direction = Transliterator::FORWARD): ?Transliterator {
    return Transliterator::__create('transliterator_create', $id, $direction);
}
function transliterator_create_from_rules(string $rules, int $direction = Transliterator::FORWARD): ?Transliterator {
    return Transliterator::__fromRules('transliterator_create_from_rules', $rules, $direction);
}
function transliterator_create_inverse(Transliterator $transliterator): ?Transliterator {
    return $transliterator->__inverse('transliterator_create_inverse');
}
function transliterator_list_ids(): array|false { return Transliterator::listIDs(); }
function transliterator_transliterate(Transliterator|string $transliterator, string $string, int $start = 0, int $end = -1): string|false {
    if (is_string($transliterator)) {
        $t = Transliterator::__create('transliterator_transliterate', $transliterator, Transliterator::FORWARD);
        if ($t === null) {
            __warning_from_caller('transliterator_transliterate(): Could not create transliterator with ID "' . $transliterator . '" (' . intl_get_error_message() . ')');
            return false;
        }
        $transliterator = $t;
    }
    return $transliterator->__run('transliterator_transliterate', $string, $start, $end, 1);
}
function transliterator_get_error_code(Transliterator $transliterator): int|false { return $transliterator->getErrorCode(); }
function transliterator_get_error_message(Transliterator $transliterator): string|false { return $transliterator->getErrorMessage(); }

class IntlDateFormatter {
    const FULL = 0; const LONG = 1; const MEDIUM = 2; const SHORT = 3; const NONE = -1;
    const RELATIVE_FULL = 128; const RELATIVE_LONG = 129; const RELATIVE_MEDIUM = 130;
    const RELATIVE_SHORT = 131; const PATTERN = -2; const GREGORIAN = 1; const TRADITIONAL = 0;

    private $__h = 0;
    private $__ec = 0;
    private $__em = '';
    private $__date = 0;
    private $__time = 0;
    private $__cal = 1;
    private $__loc = '';
    private static $__quiet = null;

    public function __construct(?string $locale, ?int $dateType = self::FULL, ?int $timeType = self::FULL,
                                $timezone = null, $calendar = null, ?string $pattern = null) {
        $fn = self::$__quiet ?? 'IntlDateFormatter::__construct';
        $quiet = self::$__quiet !== null;
        self::$__quiet = null;
        __intl_err(0, '');
        $locale = ($locale === null || $locale === '') ? Locale::__default() : $locale;
        if (strlen($locale) > INTL_MAX_LOCALE_LEN || __intl_loc_iso3($locale) === '') {
            throw new ValueError($fn . '(): Argument #1 ($locale) "' . $locale . '" is invalid');
        }
        $dateType ??= self::FULL;
        $timeType ??= self::FULL;
        $msg = null;
        if (!self::__styleOk($dateType)) { $msg = 'invalid date format style'; }
        elseif (!self::__styleOk($timeType)) { $msg = 'invalid time format style'; }
        elseif ($calendar !== null && $calendar !== self::GREGORIAN && $calendar !== self::TRADITIONAL) { $msg = self::__calMsg(); }
        if ($msg !== null) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): ' . $msg);
            if (!$quiet) { throw new IntlException($fn . '(): ' . $msg); }
            return;
        }
        $tz = self::__tz($fn, $timezone);
        $this->__cal = $calendar ?? self::GREGORIAN;
        $this->__h = __datefmt_open($locale, $dateType, $timeType, $tz, $pattern, $this->__cal === self::GREGORIAN);
        if ($this->__h === 0) {
            $st = __intl_status();
            $m = ($st === U_INVALID_CHAR_FOUND) ? 'error converting pattern to UTF-16' : 'date formatter creation failed';
            __intl_err($st, $fn . '(): ' . $m);
            if (!$quiet) { throw new IntlException($fn . '(): ' . $m); }
            return;
        }
        $this->__date = $dateType;
        $this->__time = $timeType;
        $this->__loc = $locale;
    }
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    public function __clone() {
        $h = __intl_clone($this->__h);
        $this->__h = $h;
        if ($h === 0) { throw new Error('Cannot clone object of class IntlDateFormatter'); }
    }
    public static function create(?string $locale, ?int $dateType = self::FULL, ?int $timeType = self::FULL,
                                  $timezone = null, $calendar = null, ?string $pattern = null): ?IntlDateFormatter {
        return self::__create('IntlDateFormatter::create', $locale, $dateType, $timeType, $timezone, $calendar, $pattern);
    }
    public static function __create($fn, $locale, $dateType, $timeType, $timezone, $calendar, $pattern) {
        self::$__quiet = $fn;
        $f = new IntlDateFormatter($locale, $dateType, $timeType, $timezone, $calendar, $pattern);
        return $f->__h === 0 ? null : $f;
    }
    public static function __styleOk($s) {
        return ($s >= -2 && $s <= 3) || ($s >= 128 && $s <= 131);
    }
    public static function __calMsg() {
        return "Invalid value for calendar type; it must be one of IntlDateFormatter::TRADITIONAL (locale's default calendar) or IntlDateFormatter::GREGORIAN. Alternatively, it can be an IntlCalendar object";
    }
    // timezone_process_timezone_argument: null → PHP's default zone; a
    // DateTimeZone by name, offsets as ICU's "GMT+hh:mm"; unknown → throws.
    public static function __tz($fn, $tz) {
        if ($tz === null) { $id = date_default_timezone_get(); }
        elseif ($tz instanceof DateTimeZone) {
            $id = $tz->getName();
            if ($id !== '' && ($id[0] === '+' || $id[0] === '-')) { $id = 'GMT' . $id; }
        } else { $id = (string)$tz; }
        if (!__datefmt_tz_ok($id)) {
            throw new IntlException($fn . '(): No such time zone: "' . $id . '"');
        }
        return $id;
    }
    public function __reset() { $this->__ec = 0; $this->__em = ''; __intl_err(0, ''); }
    public function __fail($fn, $msg, $code = null) {
        $this->__ec = $code ?? __intl_status();
        $this->__em = $fn . '(): ' . $msg;
        __intl_err($this->__ec, $this->__em);
        return false;
    }
    // intl_zval_to_millis.
    public function __millis($fn, $v) {
        if (is_int($v) || is_float($v)) { return $v * 1000.0; }
        if (is_string($v)) {
            if (is_numeric($v)) { return ($v + 0) * 1000.0; }
            return $this->__fail($fn, "string '" . $v . "' is not numeric, which would be required for it to be a valid date", U_ILLEGAL_ARGUMENT_ERROR);
        }
        if ($v instanceof DateTimeInterface) { return $v->getTimestamp() * 1000.0 + ((int)$v->format('u')) / 1000; }
        if (is_object($v)) {
            return $this->__fail($fn, 'invalid object type for date/time (only IntlCalendar and DateTimeInterface permitted)', U_ILLEGAL_ARGUMENT_ERROR);
        }
        if (is_array($v)) {
            $t = [];
            foreach (['tm_year', 'tm_mon', 'tm_mday', 'tm_hour', 'tm_min', 'tm_sec'] as $k) { $t[] = isset($v[$k]) ? (int)$v[$k] : 0; }
            $r = __datefmt_wall(__datefmt_get($this->__h, 2), $t[0] + 1900, $t[1], $t[2], $t[3], $t[4], $t[5]);
            return $r === false ? $this->__fail($fn, 'Date formatting failed') : $r;
        }
        return $this->__fail($fn, 'invalid PHP type for date', U_ILLEGAL_ARGUMENT_ERROR);
    }
    public function format($datetime): string|false { return $this->__format('IntlDateFormatter::format', $datetime); }
    public function __format($fn, $datetime) {
        $this->__reset();
        $ms = $this->__millis($fn, $datetime);
        if ($ms === false) { return false; }
        $r = __datefmt_format($this->__h, $ms);
        return $r === false ? $this->__fail($fn, 'Date formatting failed') : $r;
    }
    public static function formatObject($datetime, $format = null, ?string $locale = null): string|false {
        return self::__formatObject('IntlDateFormatter::formatObject', $datetime, $format, $locale);
    }
    // Unlike the methods, formatObject never clears the global error: a
    // success leaves the previous one in place.
    public static function __formatObject($fn, $datetime, $format, $locale) {
        if (!($datetime instanceof DateTimeInterface)) {
            throw new TypeError($fn . '(): Argument #1 ($datetime) must be of type object, ' . get_debug_type($datetime) . ' given');
        }
        $date = $time = self::MEDIUM; $pattern = null; $bad = null;
        if (is_array($format)) {
            $fm = array_values($format);
            if (count($fm) !== 2) { $bad = 'bad format; if array, it must have two elements'; }
            else {
                [$date, $time] = [(int)$fm[0], (int)$fm[1]];
                if (!self::__styleOk($date)) { $bad = 'bad format; the date format (first element of the array) is not valid'; }
                elseif (!self::__styleOk($time)) { $bad = 'bad format; the time format (second element of the array) is not valid'; }
            }
        } elseif (is_int($format)) {
            $date = $time = $format;
            if (!self::__styleOk($format)) { $bad = 'the date/time format type is invalid'; }
        } elseif ($format !== null) { $pattern = (string)$format; }
        if ($bad !== null) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): ' . $bad);
            return false;
        }
        [$ec, $em] = __intl_err_get();
        $f = self::__create($fn, $locale, $date, $time, $datetime->getTimezone(), self::GREGORIAN, $pattern);
        if ($f === null) { return false; }
        $r = $f->__format($fn, $datetime);
        if ($r !== false) { __intl_err($ec, $em); }
        return $r;
    }
    public function parse(string $string, &$offset = null): int|float|false {
        return $this->__parse('IntlDateFormatter::parse', $string, $offset, func_num_args() > 1);
    }
    public function __parse($fn, $string, &$offset, $hasOffset) {
        $this->__reset();
        $r = __datefmt_parse($this->__h, $string, $hasOffset ? (int)$offset : 0);
        if ($hasOffset) { $offset = __intl_pos(); }
        if ($r === false) { return $this->__fail($fn, 'Date parsing failed'); }
        $r /= 1000;
        return ($r > PHP_INT_MAX || $r < PHP_INT_MIN) ? $r : (int)$r;
    }
    public function getDateType(): int|false { $this->__reset(); return $this->__date; }
    public function getTimeType(): int|false { $this->__reset(); return $this->__time; }
    public function getCalendar(): int|false { $this->__reset(); return $this->__cal; }
    public function setCalendar($calendar): bool { return $this->__setCalendar('IntlDateFormatter::setCalendar', $calendar); }
    public function __setCalendar($fn, $calendar) {
        $this->__reset();
        $calendar ??= self::GREGORIAN;
        if ($calendar !== self::GREGORIAN && $calendar !== self::TRADITIONAL) {
            return $this->__fail($fn, self::__calMsg(), U_ILLEGAL_ARGUMENT_ERROR);
        }
        if (__datefmt_set($this->__h, 3, $calendar === self::GREGORIAN, $this->__loc, __datefmt_get($this->__h, 2)) === false) {
            return $this->__fail($fn, 'Error setting calendar');
        }
        $this->__cal = $calendar;
        return true;
    }
    public function getTimeZoneId(): string|false { $this->__reset(); return __datefmt_get($this->__h, 2); }
    public function setTimeZone($timezone): bool { return $this->__setTimeZone('IntlDateFormatter::setTimeZone', $timezone); }
    public function __setTimeZone($fn, $timezone) {
        $this->__reset();
        $id = self::__tz($fn, $timezone);
        return __datefmt_set($this->__h, 2, $id) === false ? $this->__fail($fn, 'Error setting time zone') : true;
    }
    public function getPattern(): string|false {
        $this->__reset();
        $r = __datefmt_get($this->__h, 0);
        return $r === false ? $this->__fail('IntlDateFormatter::getPattern', 'Error getting formatter pattern') : $r;
    }
    public function setPattern(string $pattern): bool { return $this->__setPattern('IntlDateFormatter::setPattern', $pattern); }
    public function __setPattern($fn, $pattern) {
        $this->__reset();
        return __datefmt_set($this->__h, 0, $pattern) === false
            ? $this->__fail($fn, 'Error converting pattern to UTF-16') : true;
    }
    public function getLocale(int $type = ULOC_ACTUAL_LOCALE): string|false {
        $this->__reset();
        $r = __intl_obj_locale($this->__h, $type);
        return $r === false ? $this->__fail('IntlDateFormatter::getLocale', 'Error getting locale') : $r;
    }
    public function isLenient(): bool { $this->__reset(); return __datefmt_get($this->__h, 1); }
    public function setLenient(bool $lenient): void { $this->__reset(); __datefmt_set($this->__h, 1, $lenient); }
    public function getErrorCode(): int { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

function datefmt_create(?string $locale, ?int $dateType = IntlDateFormatter::FULL, ?int $timeType = IntlDateFormatter::FULL,
                        $timezone = null, $calendar = null, ?string $pattern = null): ?IntlDateFormatter {
    return IntlDateFormatter::__create('datefmt_create', $locale, $dateType, $timeType, $timezone, $calendar, $pattern);
}
function datefmt_format(IntlDateFormatter $formatter, $datetime): string|false { return $formatter->__format('datefmt_format', $datetime); }
function datefmt_format_object($datetime, $format = null, ?string $locale = null): string|false {
    return IntlDateFormatter::__formatObject('datefmt_format_object', $datetime, $format, $locale);
}
function datefmt_parse(IntlDateFormatter $formatter, string $string, &$offset = null): int|float|false {
    return $formatter->__parse('datefmt_parse', $string, $offset, func_num_args() > 2);
}
function datefmt_get_datetype(IntlDateFormatter $formatter): int|false { return $formatter->getDateType(); }
function datefmt_get_timetype(IntlDateFormatter $formatter): int|false { return $formatter->getTimeType(); }
function datefmt_get_calendar(IntlDateFormatter $formatter): int|false { return $formatter->getCalendar(); }
function datefmt_set_calendar(IntlDateFormatter $formatter, $calendar): bool { return $formatter->__setCalendar('datefmt_set_calendar', $calendar); }
function datefmt_get_timezone_id(IntlDateFormatter $formatter): string|false { return $formatter->getTimeZoneId(); }
function datefmt_set_timezone(IntlDateFormatter $formatter, $timezone): bool { return $formatter->__setTimeZone('datefmt_set_timezone', $timezone); }
function datefmt_get_pattern(IntlDateFormatter $formatter): string|false { return $formatter->getPattern(); }
function datefmt_set_pattern(IntlDateFormatter $formatter, string $pattern): bool { return $formatter->__setPattern('datefmt_set_pattern', $pattern); }
function datefmt_get_locale(IntlDateFormatter $formatter, int $type = ULOC_ACTUAL_LOCALE): string|false { return $formatter->getLocale($type); }
function datefmt_is_lenient(IntlDateFormatter $formatter): bool { return $formatter->isLenient(); }
function datefmt_set_lenient(IntlDateFormatter $formatter, bool $lenient): void { $formatter->setLenient($lenient); }
function datefmt_get_error_code(IntlDateFormatter $formatter): int { return $formatter->getErrorCode(); }
function datefmt_get_error_message(IntlDateFormatter $formatter): string { return $formatter->getErrorMessage(); }
