// ============================== ext/intl ==============================
// NumberFormatter, Collator and Locale (+ numfmt_*/collator_*/locale_*) over
// the system ICU (php-builtins intl.rs → php_types::icuio: the same ICU the
// oracle's intl links, so output bytes are identical). The native object
// lives in a host table addressed by $__h (freed by __destruct). Error model
// of ext/intl: every call resets the global error (intl_get_error_*) and,
// except getErrorCode/getErrorMessage, the object's; a failure sets both to
// "<fn>(): <text>" + the ICU code. The `__*` helper methods take the calling
// function's name so the procedural twins report under their own name.
// Not modelled yet: IntlCalendar (and the IntlDateFormatter methods that
// return it), ResourceBundle.

// intl_errors_set: the global error, then (for a custom message) the
// deprecated intl.error_level diagnostic and intl.use_exceptions' IntlException.
// Constructors run with both forced off in ext/intl and throw on their own.
function __intl_err($code, $msg) {
    __intl_err_raw($code, $msg);
    if ($msg === null || $msg === '') { return; }
    $lvl = (int)ini_get('intl.error_level');
    if ($lvl !== 0 && !str_contains($msg, '::__construct(): ')) {
        if ($lvl & (E_NOTICE | E_USER_NOTICE)) { __notice_from_caller($msg); }
        elseif ($lvl & (E_DEPRECATED | E_USER_DEPRECATED)) { __deprecated_from_caller($msg); }
        else { __warning_from_caller($msg); }
    }
    if (ini_get('intl.use_exceptions')) { throw new IntlException($msg); }
}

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
    #[\Deprecated(since: '8.3')] const TYPE_CURRENCY = 4;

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
        if (strlen($locale) > INTL_MAX_LOCALE_LEN) {
            $msg = $fn . '(): Locale string too long, should be no longer than ' . INTL_MAX_LOCALE_LEN . ' characters';
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $msg);
            if (!$quiet) { throw new IntlException($msg); }
            return;
        }
        if ($this->__h !== 0) { throw new Error('NumberFormatter object is already constructed'); }
        if ($locale === '') { $locale = Locale::__default(); }
        if (__intl_loc_iso3($locale) === '') {
            throw new ValueError($fn . '(): Argument #1 ($locale) "' . $locale . '" is invalid');
        }
        $this->__h = __numfmt_open(Locale::__canon($locale), $style, $pattern);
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
    public function __clone() { if ($this->__h === 0) { throw new Error('Cannot clone uninitialized NumberFormatter'); }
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

    public function format(int|float $num, int $type = self::TYPE_DEFAULT): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__format('NumberFormatter::format', $num, $type);
    }
    public function __format($fn, $num, $type) {
        $this->__reset();
        if ($type === self::TYPE_DEFAULT) {
            $type = is_int($num) ? self::TYPE_INT64 : self::TYPE_DOUBLE;
        } elseif ($type === 4 /* TYPE_CURRENCY, deprecated: no self:: read */) {
            throw new ValueError($fn . '(): Argument #' . ($fn[0] === 'n' && $fn[1] === 'u' ? 3 : 2) . ' ($type) cannot be NumberFormatter::TYPE_CURRENCY constant, use ' . ($fn[0] === 'n' ? 'numfmt_format_currency() function' : 'NumberFormatter::formatCurrency() method') . ' instead');
        } elseif ($type < 1 || $type > 3) {
            throw new ValueError($fn . '(): Argument #' . ($fn[0] === 'n' && $fn[1] === 'u' ? 3 : 2) . ' ($type) must be a NumberFormatter::TYPE_* constant');
        }
        $r = __numfmt_format($this->__h, $type, $num);
        return $r === false ? $this->__fail($fn, 'Number formatting failed') : $r;
    }
    public function formatCurrency(float $amount, string $currency): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__formatCurrency('NumberFormatter::formatCurrency', $amount, $currency);
    }
    public function __formatCurrency($fn, $amount, $currency) {
        $this->__reset();
        $r = __numfmt_format_cur($this->__h, $amount, $currency);
        return $r === false ? $this->__fail($fn, 'Number formatting failed') : $r;
    }
    public function parse(string $string, int $type = self::TYPE_DOUBLE, &$offset = null): int|float|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__parse('NumberFormatter::parse', $string, $type, $offset, func_num_args() > 2);
    }
    public function __parse($fn, $string, $type, &$offset, $hasOffset) {
        $this->__reset();
        if ($type === 4 /* TYPE_CURRENCY, deprecated: no self:: read */) {
            throw new ValueError($fn . '(): Argument #' . ($fn[0] === 'n' ? 3 : 2) . ' ($type) cannot be NumberFormatter::TYPE_CURRENCY constant, use ' . ($fn[0] === 'n' ? 'numfmt_parse_currency() function' : 'NumberFormatter::parseCurrency() method') . ' instead');
        }
        if ($type < 1 || $type > 3) {
            throw new ValueError($fn . '(): Argument #' . ($fn[0] === 'n' && $fn[1] === 'u' ? 3 : 2) . ' ($type) must be a NumberFormatter::TYPE_* constant');
        }
        $r = __numfmt_parse($this->__h, $type, $string, $hasOffset ? (int)$offset : 0);
        if ($hasOffset) { $offset = __intl_pos(); }
        return $r === false ? $this->__fail($fn, 'Number parsing failed') : $r;
    }
    public function parseCurrency(string $string, &$currency, &$offset = null): float|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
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

    public function getAttribute(int $attribute): int|float|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__getAttribute('NumberFormatter::getAttribute', $attribute);
    }
    public function __getAttribute($fn, $attribute) {
        $this->__reset();
        if ($attribute < 0 || $attribute > 19) { return $this->__fail($fn, 'Error getting attribute value', U_UNSUPPORTED_ERROR); }
        $r = __numfmt_attr($this->__h, $attribute, $attribute === self::ROUNDING_INCREMENT);
        if ($r === -1 || $r === -1.0) { return $this->__fail($fn, 'Error getting attribute value', U_UNSUPPORTED_ERROR); }
        return $r;
    }
    public function setAttribute(int $attribute, int|float $value): bool { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__setAttribute('NumberFormatter::setAttribute', $attribute, $value);
    }
    public function __setAttribute($fn, $attribute, $value) {
        $this->__reset();
        if ($attribute < 0 || $attribute > 19) { return $this->__fail($fn, 'Error setting attribute value', U_UNSUPPORTED_ERROR); }
        __numfmt_set_attr($this->__h, $attribute, $attribute === self::ROUNDING_INCREMENT ? (float)$value : (int)$value);
        return true;
    }
    public function getTextAttribute(int $attribute): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__getText('NumberFormatter::getTextAttribute', 0, $attribute, 'Error getting attribute value');
    }
    public function setTextAttribute(int $attribute, string $value): bool { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__setText('NumberFormatter::setTextAttribute', 0, $attribute, $value, 'Error setting text attribute');
    }
    public function getSymbol(int $symbol): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__getText('NumberFormatter::getSymbol', 1, $symbol, 'Error getting symbol value');
    }
    public function setSymbol(int $symbol, string $value): bool { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__setText('NumberFormatter::setSymbol', 1, $symbol, $value, 'Error setting symbol value');
    }
    public function getPattern(): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
        return $this->__getText('NumberFormatter::getPattern', 2, 0, 'Error getting formatter pattern');
    }
    public function setPattern(string $pattern): bool { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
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
        if (__numfmt_set_text($this->__h, $kind, $tag, $value) !== false) { return true; }
        if ($kind === 2) { $pe = __intl_pe(); $msg .= ' at line ' . $pe[0] . ', offset ' . $pe[1]; }
        return $this->__fail($fn, $msg);
    }
    public function getLocale(int $type = ULOC_ACTUAL_LOCALE): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed NumberFormatter'); }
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
        if (strlen($locale) > INTL_MAX_LOCALE_LEN) {
            $msg = $fn . '(): Locale string too long, should be no longer than ' . INTL_MAX_LOCALE_LEN . ' characters';
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $msg);
            if (!$quiet) { throw new IntlException($msg); }
            return;
        }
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

    public function compare(string $string1, string $string2): int|false { if ($this->__h === 0) { throw new Error('Object not initialized'); }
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
    // collator_regular_compare_function: objects become strings; two strings
    // compare with ICU unless both are numeric; otherwise numeric strings turn
    // into numbers (collator_normalize_sort_argument) and PHP compares.
    public function __cmpRegular($a, $b) {
        if (is_object($a) && method_exists($a, "__toString")) { $a = (string)$a; }
        if (is_object($b) && method_exists($b, "__toString")) { $b = (string)$b; }
        if (is_string($a) && is_string($b)) {
            if (is_numeric($a) && is_numeric($b)) { return ($a + 0) <=> ($b + 0); }
            return (int)__coll_cmp($this->__h, $a, $b);
        }
        if (is_string($a) && is_numeric($a)) { $a = $a + 0; }
        if (is_string($b) && is_numeric($b)) { $b = $b + 0; }
        return $a <=> $b;
    }
    public function __cmpKey($a, $b) { return strcmp($a[0], $b[0]); }
    // (Method callables, not closures: prelude methods cannot own closures.)
    public function __cmpFor($flags) {
        return [$this, $flags === self::SORT_NUMERIC ? '__cmpNumeric' : ($flags === self::SORT_STRING ? '__cmpString' : '__cmpRegular')];
    }
    public function sort(array &$array, int $flags = self::SORT_REGULAR): bool { if ($this->__h === 0) { throw new Error('Object not initialized'); }
        $this->__reset();
        usort($array, $this->__cmpFor($flags));
        return true;
    }
    public function asort(array &$array, int $flags = self::SORT_REGULAR): bool { if ($this->__h === 0) { throw new Error('Object not initialized'); }
        $this->__reset();
        uasort($array, $this->__cmpFor($flags));
        return true;
    }
    public function sortWithSortKeys(array &$array): bool { if ($this->__h === 0) { throw new Error('Object not initialized'); }
        $this->__reset();
        $keys = [];
        foreach ($array as $v) { $keys[] = [(string)__coll_sortkey($this->__h, (string)$v), $v]; }
        usort($keys, [$this, '__cmpKey']);
        $array = array_column($keys, 1);
        return true;
    }
    public function getSortKey(string $string): string|false { if ($this->__h === 0) { throw new Error('Object not initialized'); }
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
    public function getLocale(int $type): string|false { if ($this->__h === 0) { throw new Error('Object not initialized'); }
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

// intl_parse_error_to_string over the last ICU parse error (__intl_pe).
function __intl_pe_str() {
    [$line, $off, $pre, $post] = __intl_pe();
    $parts = [];
    if ($line > 0) { $parts[] = 'on line ' . $line; }
    if ($off >= 0) { $parts[] = ($parts === [] ? 'at ' : '') . 'offset ' . $off; }
    if ($pre !== '') { $parts[] = 'after "' . $pre . '"'; }
    if ($post !== '') { $parts[] = 'before or at "' . $post . '"'; }
    return $parts === [] ? 'no parse error' : 'parse error ' . implode(', ', $parts);
}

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
    public static function addLikelySubtags(string $locale): string|false { return self::__likely('Locale::addLikelySubtags', $locale, true); }
    public static function minimizeSubtags(string $locale): string|false { return self::__likely('Locale::minimizeSubtags', $locale, false); }
    public static function __likely($fn, $locale, $add) {
        __intl_err(0, '');
        if ($locale === '') { $locale = self::__default(); }
        $r = strlen($locale) > INTL_MAX_LOCALE_LEN ? false : __intl_misc(0, 0, $locale, $add);
        if ($r === false) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): invalid locale'); }
        return $r;
    }
    public static function getDefault(): string { __intl_err(0, ''); return self::__default(); }
    public static function setDefault(string $locale): bool {
        self::__path('Locale::setDefault', 1, 'locale', $locale);
        ini_set('intl.default_locale', $locale === '' ? __intl_locale_default() : $locale);
        return true;
    }
    // ext/intl's LOC_GRANDFATHERED (lowercased) => LOC_PREFERRED_GRANDFATHERED.
    private static $__gf = ['art-lojban' => 'jbo', 'cel-gaulish' => 'cel-gaulish', 'en-gb-oed' => 'en-GB-oxendict', 'i-ami' => 'ami', 'i-bnn' => 'bnn', 'i-default' => 'i-default', 'i-enochian' => 'i-enochian', 'i-hak' => 'hak', 'i-klingon' => 'tlh', 'i-lux' => 'lb', 'i-mingo' => 'i-mingo', 'i-navajo' => 'nv', 'i-pwn' => 'pwn', 'i-tao' => 'tao', 'i-tay' => 'tay', 'i-tsu' => 'tsu', 'no-bok' => 'nb', 'no-nyn' => 'nn', 'sgn-be-fr' => 'sfb', 'sgn-be-nl' => 'vgt', 'sgn-br' => 'bzs', 'sgn-ch-de' => 'sgg', 'sgn-co' => 'csn', 'sgn-de' => 'gsg', 'sgn-dk' => 'dsl', 'sgn-es' => 'ssp', 'sgn-fr' => 'fsl', 'sgn-gb' => 'bfi', 'sgn-gr' => 'gss', 'sgn-ie' => 'isg', 'sgn-it' => 'ise', 'sgn-jp' => 'jsl', 'sgn-mx' => 'mfs', 'sgn-ni' => 'ncs', 'sgn-nl' => 'dse', 'sgn-no' => 'nsl', 'sgn-pt' => 'psr', 'sgn-se' => 'swl', 'sgn-us' => 'ase', 'sgn-za' => 'sfs', 'zh-cmn' => 'cmn', 'zh-cmn-hans' => 'cmn-Hans', 'zh-cmn-hant' => 'cmn-Hant', 'zh-gan' => 'gan', 'zh-guoyu' => 'cmn', 'zh-hakka' => 'hak', 'zh-min' => 'zh-min', 'zh-min-nan' => 'nan', 'zh-wuu' => 'wuu', 'zh-xiang' => 'hsn'];
    // Z_PARAM_PATH: an embedded NUL is a ValueError.
    public static function __path($fn, $n, $name, $v) {
        if (strpos($v, "\0") !== false) { throw new ValueError("$fn(): Argument #$n (\$$name) must not contain any null bytes"); }
    }
    // INTL_CHECK_LOCALE_LEN: true (error set) when the locale is too long.
    public static function __long($fn, $loc) {
        if (strlen($loc) <= INTL_MAX_LOCALE_LEN) { return false; }
        __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): Locale string too long, should be no longer than " . INTL_MAX_LOCALE_LEN . ' characters');
        return true;
    }
    public static function __isSep($c) { return $c === '_' || $c === '-'; }
    // getSingletonPos: the offset of the first singleton subtag, 0 for a
    // leading one ("x-…"), -1 for none.
    public static function __singleton($s) {
        $len = strlen($s);
        for ($i = 0; $i < $len; $i++) {
            if (!self::__isSep($s[$i])) { continue; }
            if ($i === 1) { return 0; }
            if ($i + 2 < $len && self::__isSep($s[$i + 2])) { return $i + 1; }
        }
        return -1;
    }
    // get_icu_value_internal → [result, value]: 1 found, -1 empty, 0 error.
    // canonicalize_locale_string (uloc_canonicalize, the input on failure).
    public static function __canon($loc) {
        $c = __intl_loc_part($loc, 'canonicalize');
        return is_string($c) && $c !== '' ? $c : $loc;
    }
    public static function __icu($loc, $tag, $fromParse = false) {
        if (strlen($loc) > INTL_MAX_LOCALE_LEN) { return [0, null]; }
        if ($tag !== 'canonicalize') {
            // A grandfathered or x-/i- prefixed tag yields its value WITHOUT setting
            // the result (php-src quirk: locale_parse then lists no language).
            if (isset(self::$__gf[strtolower($loc)])) { return [0, $tag === 'language' ? $loc : null]; }
            if ($fromParse) {
                if ($tag === 'language' && strlen($loc) > 1 && strpos('xXiI', $loc[0]) !== false && self::__isSep($loc[1])) { return [0, $loc]; }
                $p = self::__singleton($loc);
                if ($p === 0) { return [0, null]; }
                if ($p > 0) { $loc = substr($loc, 0, $p - 1); }
            }
        }
        $v = __intl_loc_part($loc, ['canonicalize' => 0, 'language' => 1, 'script' => 2, 'region' => 3, 'variant' => 4][$tag]);
        if ($v === false) { return [0, null]; }
        return $v === '' ? [-1, null] : [1, $v];
    }
    // get_icu_value_src_php
    public static function __part($fn, $locale, $tag) {
        __intl_err(0, '');
        self::__path($fn, 1, 'locale', $locale);
        if ($locale === '') { $locale = self::__default(); }
        if (self::__long($fn, $locale)) { return null; }
        [$r, $v] = self::__icu($locale, $tag);
        if ($r === -1) { return ''; }
        if ($v !== null) { return $v; }
        __intl_err(0, "$fn(): unable to get locale $tag");
        return null;
    }
    public static function canonicalize(string $locale): ?string { return self::__part('Locale::canonicalize', $locale, 'canonicalize'); }
    public static function getPrimaryLanguage(string $locale): ?string { return self::__part('Locale::getPrimaryLanguage', $locale, 'language'); }
    public static function getScript(string $locale): ?string { return self::__part('Locale::getScript', $locale, 'script'); }
    public static function getRegion(string $locale): ?string { return self::__part('Locale::getRegion', $locale, 'region'); }
    // get_icu_disp_value_src_php
    public static function __disp($fn, $locale, $displayLocale, $tag) {
        __intl_err(0, '');
        self::__path($fn, 1, 'locale', $locale);
        if ($displayLocale !== null) { self::__path($fn, 2, 'displayLocale', $displayLocale); }
        if (strlen($locale) > 157) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): name too long"); return false; }
        if ($locale === '') { $locale = self::__default(); }
        if ($tag !== 'name') {
            $k = strtolower($locale);
            if (isset(self::$__gf[$k])) {
                if ($tag !== 'language') { return false; }
                $locale = self::$__gf[$k];
            }
        }
        $r = __intl_loc_disp($locale, $displayLocale ?? self::__default(), ['name' => 0, 'language' => 1, 'script' => 2, 'region' => 3, 'variant' => 4][$tag]);
        if ($r === false) { __intl_err(__intl_status(), "$fn(): unable to get locale $tag"); }
        return $r;
    }
    public static function getDisplayName(string $locale, ?string $displayLocale = null): string|false { return self::__disp('Locale::getDisplayName', $locale, $displayLocale, 'name'); }
    public static function getDisplayLanguage(string $locale, ?string $displayLocale = null): string|false { return self::__disp('Locale::getDisplayLanguage', $locale, $displayLocale, 'language'); }
    public static function getDisplayScript(string $locale, ?string $displayLocale = null): string|false { return self::__disp('Locale::getDisplayScript', $locale, $displayLocale, 'script'); }
    public static function getDisplayRegion(string $locale, ?string $displayLocale = null): string|false { return self::__disp('Locale::getDisplayRegion', $locale, $displayLocale, 'region'); }
    public static function getDisplayVariant(string $locale, ?string $displayLocale = null): string|false { return self::__disp('Locale::getDisplayVariant', $locale, $displayLocale, 'variant'); }
    // php_strtok_r over "-_": the first token, then the following ones while
    // they are longer than one character.
    public static function __toks($v) {
        $out = [];
        foreach (preg_split('/[-_]+/', $v, -1, PREG_SPLIT_NO_EMPTY) as $i => $t) {
            if ($i > 0 && strlen($t) <= 1) { break; }
            $out[] = $t;
        }
        return $out;
    }
    // get_private_subtags: what follows the "x" singleton, null if nothing.
    public static function __privateTags($s) {
        $len = strlen($s);
        if ($len === 0) { return null; }
        while (($p = self::__singleton($s)) > -1) {
            if ($s[$p] === 'x' || $s[$p] === 'X') { return $p + 2 === $len ? null : substr($s, $p + 2); }
            if ($p + 1 >= $len) { return null; }
            $s = substr($s, $p + 1);
            $len = strlen($s);
        }
        return null;
    }
    public static function parseLocale(string $locale): ?array { return self::__parse('Locale::parseLocale', $locale); }
    public static function __parse($fn, $locale) {
        __intl_err(0, '');
        self::__path($fn, 1, 'locale', $locale);
        if (self::__long($fn, $locale)) { return null; }
        if ($locale === '') { $locale = self::__default(); }
        if (isset(self::$__gf[strtolower($locale)])) { return ['grandfathered' => $locale]; }
        $out = [];
        foreach (['language', 'script', 'region'] as $t) {
            [$r, $v] = self::__icu($locale, $t, true);
            if ($r === 1) { $out[$t] = $v; }
        }
        [$r, $v] = self::__icu($locale, 'variant', true);
        if ($r > 0) { foreach (self::__toks($v) as $i => $t) { $out['variant' . $i] = $t; } }
        $p = self::__privateTags($locale);
        if ($p !== null) { foreach (self::__toks($p) as $i => $t) { $out['private' . $i] = $t; } }
        return $out;
    }
    public static function getAllVariants(string $locale): ?array { return self::__variants('Locale::getAllVariants', $locale); }
    public static function __variants($fn, $locale) {
        __intl_err(0, '');
        self::__path($fn, 1, 'locale', $locale);
        if ($locale === '') { $locale = self::__default(); }
        if (self::__long($fn, $locale)) { return null; }
        if (isset(self::$__gf[strtolower($locale)])) { return []; }
        [$r, $v] = self::__icu($locale, 'variant');
        return $r > 0 ? self::__toks($v) : [];
    }
    public static function getKeywords(string $locale): array|false|null { return self::__keywords('Locale::getKeywords', $locale); }
    public static function __keywords($fn, $locale) {
        __intl_err(0, '');
        self::__path($fn, 1, 'locale', $locale);
        if (self::__long($fn, $locale)) { return null; }
        if ($locale === '') { $locale = self::__default(); }
        $r = __intl_loc_keywords($locale);
        if ($r === false) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): Error encountered while getting the keyword value for the keyword"); }
        return $r;
    }
    public static function composeLocale(array $subtags): string|false { return self::__compose('Locale::composeLocale', $subtags); }
    // locale_compose: append_key_value / append_multiple_key_values return
    // 0 (SUCCESS), -1 (FAILURE: not a string) or 1 (LOC_NOT_FOUND).
    public static function __kv(&$out, $a, $k) {
        if (!array_key_exists($k, $a)) { return 1; }
        if (!is_string($a[$k])) { return -1; }
        if ($k !== 'language' && $k !== 'grandfathered') { $out .= '_'; }
        $out .= $a[$k];
        return 0;
    }
    public static function __kvs(&$out, $a, $k, $max) {
        $vals = [];
        if (array_key_exists($k, $a)) {
            if (is_string($a[$k])) { $vals = [$a[$k]]; }
            elseif (is_array($a[$k])) { $vals = $a[$k]; }
            else { return -1; }
        } else {
            for ($i = 0; $i < $max; $i++) { if (array_key_exists($k . $i, $a)) { $vals[] = $a[$k . $i]; } }
        }
        $first = true;
        foreach ($vals as $v) {
            if (!is_string($v)) { return -1; }
            if ($first && $k === 'private') { $out .= '_x'; }
            $first = false;
            $out .= '_' . $v;
        }
        return 0;
    }
    public static function __compose($fn, $subtags) {
        __intl_err(0, '');
        if ($subtags === []) { return false; }
        $out = '';
        $r = self::__kv($out, $subtags, 'grandfathered');
        if ($r === 0) { return $out; }
        if ($r !== -1) { $r = self::__kv($out, $subtags, 'language'); }
        if ($r === 1) { throw new ValueError($fn . '(): Argument #1 ($subtags) must contain a "language" key'); }
        if ($r === -1 || self::__kvs($out, $subtags, 'extlang', 3) === -1 || self::__kv($out, $subtags, 'script') === -1
            || self::__kv($out, $subtags, 'region') === -1 || self::__kvs($out, $subtags, 'variant', 15) === -1
            || self::__kvs($out, $subtags, 'private', 15) === -1) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): parameter array element is not a string");
            return false;
        }
        return $out;
    }
    public static function isRightToLeft(string $locale): bool { return self::__rtl('Locale::isRightToLeft', $locale); }
    public static function __rtl($fn, $locale) {
        // php 8.5.7 does not reset the intl error here (fixed after 8.5.7).
        self::__path($fn, 1, 'locale', $locale);
        return __intl_loc_rtl($locale === '' ? self::__default() : $locale);
    }
    public static function acceptFromHttp(string $header): string|false { return self::__accept('Locale::acceptFromHttp', $header); }
    public static function __accept($fn, $header) {
        if (strlen($header) > 157) {
            foreach (explode(',', $header) as $part) {
                if (strlen($part) > 157) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): locale string too long"); return false; }
            }
        }
        return __intl_accept($header);
    }
    // strToMatch: lowercase, '-' → '_'.
    public static function __match($s) { return str_replace('-', '_', strtolower($s)); }
    // getStrrtokenPos: the separator before the last subtag, skipping back
    // over a singleton ("x", "u"); -1 when nothing is left to strip.
    public static function __cut($s, $pos) {
        for ($i = $pos - 1; $i >= 0; $i--) {
            if (self::__isSep($s[$i]) || $s[$i] === '@') {
                $r = ($i >= 2 && self::__isSep($s[$i - 2])) ? $i - 2 : $i;
                return $r < 1 ? -1 : $r;
            }
        }
        return -1;
    }
    public static function lookup(array $languageTag, string $locale, bool $canonicalize = false, ?string $defaultLocale = null): ?string {
        return self::__lookup('Locale::lookup', $languageTag, $locale, $canonicalize, $defaultLocale);
    }
    public static function __lookup($fn, $languageTag, $locale, $canonicalize, $defaultLocale) {
        __intl_err(0, '');
        self::__path($fn, 2, 'locale', $locale);
        if ($defaultLocale !== null) { self::__path($fn, 4, 'defaultLocale', $defaultLocale); }
        if ($locale === '') { $locale = $defaultLocale ?? self::__default(); }
        if (self::__long($fn, $locale)) { return null; }
        if ($languageTag === []) { return ''; } // 8.5.7: the fallback is ignored here
        $cur = [];
        foreach ($languageTag as $t) {
            if (!is_string($t)) { throw new TypeError("$fn(): Argument #2 (\$locale) must only contain string values"); }
            self::__path($fn, 2, 'locale', $t);
            if ($t === '') { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): unable to canonicalize lang_tag"); return $defaultLocale ?? ''; }
            $cur[] = [self::__match($t), $t];
        }
        if ($canonicalize) {
            foreach ($cur as $i => $c) {
                [$r, $v] = self::__icu($c[0], 'canonicalize');
                if ($r !== 1) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): unable to canonicalize lang_tag"); return $defaultLocale ?? ''; }
                $cur[$i][0] = self::__match($v);
            }
            [$r, $v] = self::__icu($locale, 'canonicalize');
            if ($r !== 1) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): unable to canonicalize loc_range"); return $defaultLocale ?? ''; }
            $locale = $v;
        }
        if ($locale === '') { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, "$fn(): unable to canonicalize lang_tag"); return $defaultLocale ?? ''; }
        $range = self::__match($locale);
        $pos = strlen($range);
        while ($pos > 0) {
            foreach ($cur as [$m, $orig]) {
                if (strlen($m) === $pos && strncmp($range, $m, $pos) === 0) {
                    $res = $canonicalize ? $m : $orig;
                    return $res === '' ? ($defaultLocale ?? '') : $res;
                }
            }
            $pos = self::__cut($range, $pos);
        }
        return $defaultLocale ?? '';
    }
    public static function filterMatches(string $languageTag, string $locale, bool $canonicalize = false): ?bool {
        return self::__filter('Locale::filterMatches', $languageTag, $locale, $canonicalize);
    }
    public static function __filter($fn, $languageTag, $locale, $canonicalize) {
        __intl_err(0, '');
        self::__path($fn, 1, 'languageTag', $languageTag);
        self::__path($fn, 2, 'locale', $locale);
        if ($locale === '') { $locale = self::__default(); }
        if ($locale === '*') { return true; }
        if (self::__long($fn, $locale) || self::__long($fn, $languageTag)) { return null; }
        $range = $locale;
        $tag = $languageTag;
        if ($canonicalize) {
            [$r, $range] = self::__icu($locale, 'canonicalize');
            if ($r <= 0) { __intl_err(0, "$fn(): unable to canonicalize loc_range"); return false; }
            [$r, $tag] = self::__icu($languageTag, 'canonicalize');
            if ($r <= 0) { __intl_err(0, "$fn(): unable to canonicalize lang_tag"); return false; }
        }
        if ($tag === '' || $range === '') { return false; }
        $tag = self::__match($tag);
        $range = self::__match($range);
        if (strncmp($tag, $range, strlen($range)) !== 0) { return false; }
        $c = substr($tag, strlen($range), 1);
        return $c === '' || $c === '_' || ($canonicalize && $c === '@');
    }
}

function locale_get_default(): string { return Locale::getDefault(); }
function locale_set_default(string $locale): bool {
    Locale::__path('locale_set_default', 1, 'locale', $locale);
    return Locale::setDefault($locale);
}
function locale_canonicalize(string $locale): ?string { return Locale::__part('locale_canonicalize', $locale, 'canonicalize'); }
function locale_get_primary_language(string $locale): ?string { return Locale::__part('locale_get_primary_language', $locale, 'language'); }
function locale_get_script(string $locale): ?string { return Locale::__part('locale_get_script', $locale, 'script'); }
function locale_get_region(string $locale): ?string { return Locale::__part('locale_get_region', $locale, 'region'); }
function locale_get_display_name(string $locale, ?string $displayLocale = null): string|false { return Locale::__disp('locale_get_display_name', $locale, $displayLocale, 'name'); }
function locale_get_display_language(string $locale, ?string $displayLocale = null): string|false { return Locale::__disp('locale_get_display_language', $locale, $displayLocale, 'language'); }
function locale_get_display_script(string $locale, ?string $displayLocale = null): string|false { return Locale::__disp('locale_get_display_script', $locale, $displayLocale, 'script'); }
function locale_get_display_region(string $locale, ?string $displayLocale = null): string|false { return Locale::__disp('locale_get_display_region', $locale, $displayLocale, 'region'); }
function locale_get_display_variant(string $locale, ?string $displayLocale = null): string|false { return Locale::__disp('locale_get_display_variant', $locale, $displayLocale, 'variant'); }
function locale_parse(string $locale): ?array { return Locale::__parse('locale_parse', $locale); }
function locale_get_all_variants(string $locale): ?array { return Locale::__variants('locale_get_all_variants', $locale); }
function locale_get_keywords(string $locale): array|false|null { return Locale::__keywords('locale_get_keywords', $locale); }
function locale_compose(array $subtags): string|false { return Locale::__compose('locale_compose', $subtags); }
function locale_is_right_to_left(string $locale): bool { return Locale::__rtl('locale_is_right_to_left', $locale); }
function locale_accept_from_http(string $header): string|false { return Locale::__accept('locale_accept_from_http', $header); }
function locale_lookup(array $languageTag, string $locale, bool $canonicalize = false, ?string $defaultLocale = null): ?string {
    return Locale::__lookup('locale_lookup', $languageTag, $locale, $canonicalize, $defaultLocale);
}
function locale_filter_matches(string $languageTag, string $locale, bool $canonicalize = false): ?bool {
    return Locale::__filter('locale_filter_matches', $languageTag, $locale, $canonicalize);
}

// Transliterator: public readonly $id like ext/intl, so the native handle and
// error pair cannot be props (they would show in var_dump/print_r/casts):
// they live in a private static map keyed by spl_object_id, dropped by
// __destruct before the id can be reused. `__o` (hidden like an opaque
// class's slots, php_types::hidden_prop_owner) names the map entry, so a
// clone duplicates its source's native object (createFromRules() ones too).
class Transliterator {
    const FORWARD = 0;
    const REVERSE = 1;
    public readonly string $id;
    private static $__n = [];
    private $__o = 0;

    private function __construct() {}
    public function __destruct() {
        $k = spl_object_id($this);
        if (isset(self::$__n[$k])) { __intl_free(self::$__n[$k][0]); unset(self::$__n[$k]); }
    }
    public function __clone() {
        $src = self::$__n[$this->__o][0] ?? 0;
        $this->__o = spl_object_id($this);
        self::$__n[$this->__o] = [$src ? __intl_clone($src) : 0, 0, ''];
    }
    public static function __wrap($h) {
        $t = new Transliterator();
        $t->id = __trans_id($h);
        $t->__o = spl_object_id($t);
        self::$__n[$t->__o] = [$h, 0, ''];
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
            } else {
                $msg = 'unable to create ICU transliterator from rules (' . __intl_pe_str() . ')';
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
        // ext/intl numbers these as the method does even for the procedural
        // form (whose object is set by then), naming them from its own arginfo.
        $na = $argoff ? 'string' : 'start'; $nb = $argoff ? 'start' : 'end';
        if ($end < -1) { throw new ValueError($fn . "(): Argument #3 (\$$nb) must be greater than or equal to -1"); }
        if ($start < 0) { throw new ValueError($fn . "(): Argument #2 (\$$na) must be greater than or equal to 0"); }
        if ($end !== -1 && $start > $end) {
            throw new ValueError($fn . "(): Argument #2 (\$$na) must be less than or equal to argument #3 (\$end)");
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

    public function __construct(?string $locale, int $dateType = self::FULL, int $timeType = self::FULL,
                                $timezone = null, $calendar = null, ?string $pattern = null) {
        $fn = self::$__quiet ?? 'IntlDateFormatter::__construct';
        $quiet = self::$__quiet !== null;
        self::$__quiet = null;
        __intl_err(0, '');
        self::__zppTz($fn, $timezone, 4, 'timezone');
        $calendar = self::__zppCal($fn, $calendar, 5);
        if ($this->__h !== 0) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): cannot call constructor twice');
            if (!$quiet) { throw new IntlException($fn . '(): cannot call constructor twice'); }
            return;
        }
        $dateType ??= self::FULL;
        $timeType ??= self::FULL;
        $msg = null;
        if (!self::__styleOk($dateType)) { $msg = 'invalid date format style'; }
        elseif (!self::__styleOk($timeType)) { $msg = 'invalid time format style'; }
        elseif ($dateType === self::PATTERN && $timeType !== self::PATTERN) {
            $msg = 'datefmt_create: time format must be IntlDateFormatter::PATTERN if date format is IntlDateFormatter::PATTERN';
        }
        if ($msg === null) {
            $locale = ($locale === null || $locale === '') ? Locale::__default() : $locale;
            $canon = Locale::__canon($locale);
            if (strlen($locale) > INTL_MAX_LOCALE_LEN || __intl_loc_iso3($canon) === '') {
                throw new ValueError($fn . '(): Argument #1 ($locale) "' . $locale . '" is invalid');
            }
            $locale = $canon;
            if ($calendar !== null && $calendar !== self::GREGORIAN && $calendar !== self::TRADITIONAL
                && !($calendar instanceof IntlCalendar)) { $msg = self::__calMsg(); }
        }
        if ($msg !== null) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): ' . $msg);
            if (!$quiet) { throw new IntlException($fn . '(): ' . $msg); }
            return;
        }
        // An IntlCalendar brings its own zone unless one is given.
        $calObj = $calendar instanceof IntlCalendar ? $calendar : null;
        $tz = ($timezone === null && $calObj !== null) ? __cal(10, $calObj->__hid()) : self::__tz($fn, $timezone);
        if ($tz === false) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, __intl_err_get()[1]);
            if (!$quiet) { throw new IntlException(__intl_err_get()[1]); }
            return;
        }
        $this->__cal = $calObj !== null ? false : ($calendar ?? self::GREGORIAN);
        $this->__h = __datefmt_open($locale, $dateType, $timeType, $tz, $pattern, $this->__cal === self::GREGORIAN);
        if ($this->__h !== 0 && $calObj !== null) {
            __datefmt_cal(1, $this->__h, $calObj->__hid());
            if ($timezone !== null) { __datefmt_set($this->__h, 2, $tz); }
        }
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
    public function __clone() { if ($this->__h === 0) { throw new Error('Cannot clone uninitialized IntlDateFormatter'); }
        $h = __intl_clone($this->__h);
        $this->__h = $h;
        if ($h === 0) { throw new Error('Cannot clone object of class IntlDateFormatter'); }
    }
    public static function create(?string $locale, int $dateType = self::FULL, int $timeType = self::FULL,
                                  $timezone = null, $calendar = null, ?string $pattern = null): ?IntlDateFormatter {
        return self::__create('IntlDateFormatter::create', $locale, $dateType, $timeType, $timezone, $calendar, $pattern);
    }
    public static function __create($fn, $locale, $dateType, $timeType, $timezone, $calendar, $pattern) {
        self::$__quiet = $fn;
        $f = new IntlDateFormatter($locale, $dateType, $timeType, $timezone, $calendar, $pattern);
        return $f->__h === 0 ? null : $f;
    }
    // dateformat_format_object.cpp valid_format: kNone, kFull..kShort(+kRelative), ints only.
    public static function __objStyleOk($s) {
        return is_int($s) && (($s >= -1 && $s <= 3) || ($s >= 128 && $s <= 131));
    }
    public static function __styleOk($s) {
        return ($s >= -2 && $s <= 3) || ($s >= 128 && $s <= 131);
    }
    public static function __calMsg() {
        return "Invalid value for calendar type; it must be one of IntlDateFormatter::TRADITIONAL (locale's default calendar) or IntlDateFormatter::GREGORIAN. Alternatively, it can be an IntlCalendar object";
    }
    // timezone_process_timezone_argument: null → PHP's default zone; a
    // DateTimeZone by name, offsets as ICU's "GMT+hh:mm"; unknown → throws.
    // Z_PARAM_OBJ_OR_STR_OR_NULL: scalars coerce, only arrays are rejected.
    public static function __zppTz($fn, $v, $pos, $name) {
        if (is_array($v)) {
            throw new TypeError($fn . '(): Argument #' . $pos . ' ($' . $name . ') must be of type object|string|null, array given');
        }
    }
    // Z_PARAM_OBJ_OF_CLASS_OR_LONG_OR_NULL(IntlCalendar).
    public static function __zppCal($fn, $v, $pos) {
        if ($v === null || is_int($v) || $v instanceof IntlCalendar) { return $v; }
        if (is_bool($v)) { return (int)$v; }
        if (is_string($v) && is_numeric($v)) { $v = $v + 0; if (is_int($v)) { return $v; } }
        if (is_float($v) && is_finite($v) && $v == floor($v) && $v >= -9.2233720368547758E+18 && $v < 9.2233720368547758E+18) { return (int)$v; }
        throw new TypeError($fn . '(): Argument #' . $pos . ' ($calendar) must be of type IntlCalendar|int|null, ' . get_debug_type($v) . ' given');
    }
    public static function __tz($fn, $tz) {
        if ($tz === null) { $id = date_default_timezone_get(); }
        elseif ($tz instanceof IntlTimeZone) {
            if ($tz->__tzid() === '') { throw new IntlException($fn . '(): passed IntlTimeZone is not properly constructed'); }
            return $tz->getID();
        }
        elseif ($tz instanceof DateTimeZone) {
            // Not an exception: callers report it their way (__tzErr).
            [$id, $m] = IntlTimeZone::__dtzId($tz);
            if ($m !== null) { __intl_err_raw(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): ' . $m); return false; }
            return $id;
        } else {
            $id = (string)$tz;
            if (!mb_check_encoding($id, 'UTF-8')) {
                throw new IntlException($fn . '(): Time zone identifier given is not a valid UTF-8 string');
            }
        }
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
        if ($v instanceof IntlCalendar) {
            $r = __cal(2, $v->__hid());
            return $r === false ? $this->__fail($fn, 'error retrieving the time from the IntlCalendar', U_ILLEGAL_ARGUMENT_ERROR) : $r;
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
    public function format($datetime): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } return $this->__format('IntlDateFormatter::format', $datetime); }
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
        if (!is_object($datetime)) {
            throw new TypeError($fn . '(): Argument #1 ($datetime) must be of type object, ' . get_debug_type($datetime) . ' given');
        }
        $date = $time = self::MEDIUM; $pattern = null; $bad = null;
        if (is_array($format)) {
            $fm = array_values($format);
            if (count($fm) !== 2) { $bad = 'bad format; if array, it must have two elements'; }
            else {
                [$date, $time] = $fm;
                if (!self::__objStyleOk($date)) { $bad = 'bad format; the date format (first element of the array) is not valid'; }
                elseif (!self::__objStyleOk($time)) { $bad = 'bad format; the time format (second element of the array) is not valid'; }
            }
        } elseif (is_int($format)) {
            $date = $time = $format;
            if (!self::__objStyleOk($format)) { $bad = 'the date/time format type is invalid'; }
        } elseif ($format !== null) {
            $pattern = (string)$format;
            if ($pattern === '') { $bad = 'the format is empty'; }
        }
        if ($bad === null && $datetime instanceof IntlCalendar && $datetime->__hid() === 0) {
            $bad = 'bad IntlCalendar instance: not initialized properly';
        }
        if ($bad !== null) {
            __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): ' . $bad);
            return false;
        }
        if (!($datetime instanceof DateTimeInterface) && !($datetime instanceof IntlCalendar)) {
            __intl_err(0, $fn . '(): the passed object must be an instance of either IntlCalendar or DateTimeInterface');
            return false;
        }
        [$ec, $em] = __intl_err_get();
        $f = $datetime instanceof IntlCalendar
            ? self::__create($fn, $locale, $date, $time, null, $datetime, $pattern)
            : self::__create($fn, $locale, $date, $time, $datetime->getTimezone(), self::GREGORIAN, $pattern);
        if ($f === null) { return false; }
        $r = $f->__format($fn, $datetime);
        if ($r !== false) { __intl_err_raw($ec, $em); }
        return $r;
    }
    public function parse(string $string, &$offset = null): int|float|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); }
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
    public function getDateType(): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } $this->__reset(); return $this->__date; }
    public function getTimeType(): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } $this->__reset(); return $this->__time; }
    public function getCalendar(): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } $this->__reset(); return $this->__cal; }
    public function setCalendar($calendar): bool { self::__zppCal('IntlDateFormatter::setCalendar', $calendar, 1); if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } return $this->__setCalendar('IntlDateFormatter::setCalendar', $calendar); }
    public function __setCalendar($fn, $calendar) {
        $calendar = self::__zppCal($fn, $calendar, strpos($fn, '::') === false ? 2 : 1);
        $this->__reset();
        $calendar ??= self::GREGORIAN;
        if ($calendar instanceof IntlCalendar) {
            if (__datefmt_cal(1, $this->__h, $calendar->__hid()) === false) { return $this->__fail($fn, 'Error setting calendar'); }
            $this->__cal = false;
            return true;
        }
        if ($calendar !== self::GREGORIAN && $calendar !== self::TRADITIONAL) {
            return $this->__fail($fn, self::__calMsg(), U_ILLEGAL_ARGUMENT_ERROR);
        }
        if (__datefmt_set($this->__h, 3, $calendar === self::GREGORIAN, $this->__loc, __datefmt_get($this->__h, 2)) === false) {
            return $this->__fail($fn, 'Error setting calendar');
        }
        $this->__cal = $calendar;
        return true;
    }
    public function getTimeZoneId(): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } $this->__reset(); return __datefmt_get($this->__h, 2); }
    public function getTimeZone(): IntlTimeZone|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); }
        $this->__reset();
        $id = __datefmt_get($this->__h, 2);
        return $id === false ? $this->__fail('IntlDateFormatter::getTimeZone', 'Unable to get time zone') : IntlTimeZone::__wrap($id);
    }
    public function getCalendarObject(): IntlCalendar|false|null { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); }
        $this->__reset();
        $h = __datefmt_cal(0, $this->__h);
        return $h === 0 ? $this->__fail('IntlDateFormatter::getCalendarObject', 'Unable to clone the calendar') : IntlCalendar::__wrap($h);
    }
    public function parseToCalendar(string $string, &$offset = null): int|float|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); }
        return $this->__parseCal('IntlDateFormatter::parseToCalendar', 2, $string, $offset, func_num_args() > 1);
    }
    public function localtime(string $string, &$offset = null): array|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); }
        return $this->__parseCal('IntlDateFormatter::localtime', 3, $string, $offset, func_num_args() > 1);
    }
    // Both parse into the formatter's own calendar (fields the text lacks
    // keep their previous values, as in ext/intl).
    public function __parseCal($fn, $op, $string, &$offset, $hasOffset) {
        $this->__reset();
        $pos = 0;
        if ($hasOffset && $op === 2) {
            // datefmt_parse_to_calendar: zval_try_get_long, then int32 and length checks.
            $o = $offset;
            if (is_string($o) && is_numeric($o)) { $o = $o + 0; }
            if (!($o === null || is_bool($o) || is_int($o) || is_float($o))) {
                throw new TypeError($fn . '(): Argument #2 ($offset) must be of type int, ' . get_debug_type($o) . ' given');
            }
            $o = (int)$o;
            if ($o < -2147483648 || $o > 2147483647) {
                __intl_err_raw(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): String index is out of valid range.');
                return false;
            }
            if ($o !== -1 && $o > strlen($string)) { return false; }
            $pos = $o;
        } elseif ($hasOffset) { $pos = (int)$offset; }
        $r = __datefmt_cal($op, $this->__h, $string, $pos);
        if ($hasOffset) { $offset = __intl_pos(); }
        if ($r === false) { return $this->__fail($fn, $op === 2 ? 'Calendar parsing failed' : 'Date parsing failed'); }
        if ($op === 3) { return $r; }
        $r /= 1000;
        return ($r > PHP_INT_MAX || $r < PHP_INT_MIN) ? $r : (int)$r;
    }
    public function setTimeZone($timezone): bool { self::__zppTz('IntlDateFormatter::setTimeZone', $timezone, 1, 'timezone'); if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } return $this->__setTimeZone('IntlDateFormatter::setTimeZone', $timezone); }
    public function __setTimeZone($fn, $timezone) {
        self::__zppTz($fn, $timezone, strpos($fn, '::') === false ? 2 : 1, 'timezone');
        $this->__reset();
        $id = self::__tz($fn, $timezone);
        if ($id === false) { return $this->__fail($fn, substr(__intl_err_get()[1], strlen($fn) + 4), U_ILLEGAL_ARGUMENT_ERROR); }
        return __datefmt_set($this->__h, 2, $id) === false ? $this->__fail($fn, 'Error setting time zone') : true;
    }
    public function getPattern(): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); }
        $this->__reset();
        $r = __datefmt_get($this->__h, 0);
        return $r === false ? $this->__fail('IntlDateFormatter::getPattern', 'Error getting formatter pattern') : $r;
    }
    public function setPattern(string $pattern): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } return $this->__setPattern('IntlDateFormatter::setPattern', $pattern); }
    public function __setPattern($fn, $pattern) {
        $this->__reset();
        return __datefmt_set($this->__h, 0, $pattern) === false
            ? $this->__fail($fn, 'Error converting pattern to UTF-16') : true;
    }
    public function getLocale(int $type = ULOC_ACTUAL_LOCALE): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); }
        $this->__reset();
        $r = __intl_obj_locale($this->__h, $type);
        return $r === false ? $this->__fail('IntlDateFormatter::getLocale', 'Error getting locale') : $r;
    }
    public function isLenient(): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } $this->__reset(); return __datefmt_get($this->__h, 1); }
    public function setLenient(bool $lenient): void { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDateFormatter'); } $this->__reset(); __datefmt_set($this->__h, 1, $lenient); }
    public function getErrorCode(): int { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

function datefmt_create(?string $locale, int $dateType = IntlDateFormatter::FULL, int $timeType = IntlDateFormatter::FULL,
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
function datefmt_get_timezone(IntlDateFormatter $formatter): IntlTimeZone|false { return $formatter->getTimeZone(); }
function datefmt_get_calendar_object(IntlDateFormatter $formatter): IntlCalendar|false|null { return $formatter->getCalendarObject(); }
function datefmt_localtime(IntlDateFormatter $formatter, string $string, &$offset = null): array|false {
    return $formatter->__parseCal('datefmt_localtime', 3, $string, $offset, func_num_args() > 2);
}
function datefmt_set_timezone(IntlDateFormatter $formatter, $timezone): bool { return $formatter->__setTimeZone('datefmt_set_timezone', $timezone); }
function datefmt_get_pattern(IntlDateFormatter $formatter): string|false { return $formatter->getPattern(); }
function datefmt_set_pattern(IntlDateFormatter $formatter, string $pattern): bool { return $formatter->__setPattern('datefmt_set_pattern', $pattern); }
function datefmt_get_locale(IntlDateFormatter $formatter, int $type = ULOC_ACTUAL_LOCALE): string|false { return $formatter->getLocale($type); }
function datefmt_is_lenient(IntlDateFormatter $formatter): bool { return $formatter->isLenient(); }
function datefmt_set_lenient(IntlDateFormatter $formatter, bool $lenient): void { $formatter->setLenient($lenient); }
function datefmt_get_error_code(IntlDateFormatter $formatter): int { return $formatter->getErrorCode(); }
function datefmt_get_error_message(IntlDateFormatter $formatter): string { return $formatter->getErrorMessage(); }

// IntlChar over ICU's u_* property API (__ichar* helpers; op numbers shared
// with php_types::icuio::uchar_op). Like ext/intl's uchar.c the methods never
// reset the global error; a bad code point sets it and yields null.
class IntlChar {
    const UNICODE_VERSION = '17.0'; const CODEPOINT_MIN = 0; const CODEPOINT_MAX = 1114111; const NO_NUMERIC_VALUE = -123456789.0; const PROPERTY_ALPHABETIC = 0;
    const PROPERTY_BINARY_START = 0; const PROPERTY_ASCII_HEX_DIGIT = 1; const PROPERTY_BIDI_CONTROL = 2; const PROPERTY_BIDI_MIRRORED = 3; const PROPERTY_DASH = 4;
    const PROPERTY_DEFAULT_IGNORABLE_CODE_POINT = 5; const PROPERTY_DEPRECATED = 6; const PROPERTY_DIACRITIC = 7; const PROPERTY_EXTENDER = 8; const PROPERTY_FULL_COMPOSITION_EXCLUSION = 9;
    const PROPERTY_GRAPHEME_BASE = 10; const PROPERTY_GRAPHEME_EXTEND = 11; const PROPERTY_GRAPHEME_LINK = 12; const PROPERTY_HEX_DIGIT = 13; const PROPERTY_HYPHEN = 14;
    const PROPERTY_ID_CONTINUE = 15; const PROPERTY_ID_START = 16; const PROPERTY_IDEOGRAPHIC = 17; const PROPERTY_IDS_BINARY_OPERATOR = 18; const PROPERTY_IDS_TRINARY_OPERATOR = 19;
    const PROPERTY_IDS_UNARY_OPERATOR = 72; const PROPERTY_ID_COMPAT_MATH_START = 73; const PROPERTY_ID_COMPAT_MATH_CONTINUE = 74; const PROPERTY_JOIN_CONTROL = 20; const PROPERTY_LOGICAL_ORDER_EXCEPTION = 21;
    const PROPERTY_LOWERCASE = 22; const PROPERTY_MATH = 23; const PROPERTY_NONCHARACTER_CODE_POINT = 24; const PROPERTY_QUOTATION_MARK = 25; const PROPERTY_RADICAL = 26;
    const PROPERTY_SOFT_DOTTED = 27; const PROPERTY_TERMINAL_PUNCTUATION = 28; const PROPERTY_UNIFIED_IDEOGRAPH = 29; const PROPERTY_UPPERCASE = 30; const PROPERTY_WHITE_SPACE = 31;
    const PROPERTY_XID_CONTINUE = 32; const PROPERTY_XID_START = 33; const PROPERTY_CASE_SENSITIVE = 34; const PROPERTY_S_TERM = 35; const PROPERTY_VARIATION_SELECTOR = 36;
    const PROPERTY_NFD_INERT = 37; const PROPERTY_NFKD_INERT = 38; const PROPERTY_NFC_INERT = 39; const PROPERTY_NFKC_INERT = 40; const PROPERTY_SEGMENT_STARTER = 41;
    const PROPERTY_PATTERN_SYNTAX = 42; const PROPERTY_PATTERN_WHITE_SPACE = 43; const PROPERTY_POSIX_ALNUM = 44; const PROPERTY_POSIX_BLANK = 45; const PROPERTY_POSIX_GRAPH = 46;
    const PROPERTY_POSIX_PRINT = 47; const PROPERTY_POSIX_XDIGIT = 48; const PROPERTY_CASED = 49; const PROPERTY_CASE_IGNORABLE = 50; const PROPERTY_CHANGES_WHEN_LOWERCASED = 51;
    const PROPERTY_CHANGES_WHEN_UPPERCASED = 52; const PROPERTY_CHANGES_WHEN_TITLECASED = 53; const PROPERTY_CHANGES_WHEN_CASEFOLDED = 54; const PROPERTY_CHANGES_WHEN_CASEMAPPED = 55; const PROPERTY_CHANGES_WHEN_NFKC_CASEFOLDED = 56;
    const PROPERTY_BINARY_LIMIT = 76; const PROPERTY_BIDI_CLASS = 4096; const PROPERTY_INT_START = 4096; const PROPERTY_BLOCK = 4097; const PROPERTY_CANONICAL_COMBINING_CLASS = 4098;
    const PROPERTY_DECOMPOSITION_TYPE = 4099; const PROPERTY_EAST_ASIAN_WIDTH = 4100; const PROPERTY_GENERAL_CATEGORY = 4101; const PROPERTY_JOINING_GROUP = 4102; const PROPERTY_JOINING_TYPE = 4103;
    const PROPERTY_LINE_BREAK = 4104; const PROPERTY_NUMERIC_TYPE = 4105; const PROPERTY_SCRIPT = 4106; const PROPERTY_HANGUL_SYLLABLE_TYPE = 4107; const PROPERTY_NFD_QUICK_CHECK = 4108;
    const PROPERTY_NFKD_QUICK_CHECK = 4109; const PROPERTY_NFC_QUICK_CHECK = 4110; const PROPERTY_NFKC_QUICK_CHECK = 4111; const PROPERTY_LEAD_CANONICAL_COMBINING_CLASS = 4112; const PROPERTY_TRAIL_CANONICAL_COMBINING_CLASS = 4113;
    const PROPERTY_GRAPHEME_CLUSTER_BREAK = 4114; const PROPERTY_SENTENCE_BREAK = 4115; const PROPERTY_WORD_BREAK = 4116; const PROPERTY_BIDI_PAIRED_BRACKET_TYPE = 4117; const PROPERTY_INT_LIMIT = 4123;
    const PROPERTY_GENERAL_CATEGORY_MASK = 8192; const PROPERTY_MASK_START = 8192; const PROPERTY_MASK_LIMIT = 8193; const PROPERTY_NUMERIC_VALUE = 12288; const PROPERTY_DOUBLE_START = 12288;
    const PROPERTY_DOUBLE_LIMIT = 12289; const PROPERTY_AGE = 16384; const PROPERTY_STRING_START = 16384; const PROPERTY_BIDI_MIRRORING_GLYPH = 16385; const PROPERTY_CASE_FOLDING = 16386;
    const PROPERTY_ISO_COMMENT = 16387; const PROPERTY_LOWERCASE_MAPPING = 16388; const PROPERTY_NAME = 16389; const PROPERTY_SIMPLE_CASE_FOLDING = 16390; const PROPERTY_SIMPLE_LOWERCASE_MAPPING = 16391;
    const PROPERTY_SIMPLE_TITLECASE_MAPPING = 16392; const PROPERTY_SIMPLE_UPPERCASE_MAPPING = 16393; const PROPERTY_TITLECASE_MAPPING = 16394; const PROPERTY_UNICODE_1_NAME = 16395; const PROPERTY_UPPERCASE_MAPPING = 16396;
    const PROPERTY_BIDI_PAIRED_BRACKET = 16397; const PROPERTY_STRING_LIMIT = 16398; const PROPERTY_SCRIPT_EXTENSIONS = 28672; const PROPERTY_OTHER_PROPERTY_START = 28672; const PROPERTY_OTHER_PROPERTY_LIMIT = 28674;
    const PROPERTY_INVALID_CODE = -1; const CHAR_CATEGORY_UNASSIGNED = 0; const CHAR_CATEGORY_GENERAL_OTHER_TYPES = 0; const CHAR_CATEGORY_UPPERCASE_LETTER = 1; const CHAR_CATEGORY_LOWERCASE_LETTER = 2;
    const CHAR_CATEGORY_TITLECASE_LETTER = 3; const CHAR_CATEGORY_MODIFIER_LETTER = 4; const CHAR_CATEGORY_OTHER_LETTER = 5; const CHAR_CATEGORY_NON_SPACING_MARK = 6; const CHAR_CATEGORY_ENCLOSING_MARK = 7;
    const CHAR_CATEGORY_COMBINING_SPACING_MARK = 8; const CHAR_CATEGORY_DECIMAL_DIGIT_NUMBER = 9; const CHAR_CATEGORY_LETTER_NUMBER = 10; const CHAR_CATEGORY_OTHER_NUMBER = 11; const CHAR_CATEGORY_SPACE_SEPARATOR = 12;
    const CHAR_CATEGORY_LINE_SEPARATOR = 13; const CHAR_CATEGORY_PARAGRAPH_SEPARATOR = 14; const CHAR_CATEGORY_CONTROL_CHAR = 15; const CHAR_CATEGORY_FORMAT_CHAR = 16; const CHAR_CATEGORY_PRIVATE_USE_CHAR = 17;
    const CHAR_CATEGORY_SURROGATE = 18; const CHAR_CATEGORY_DASH_PUNCTUATION = 19; const CHAR_CATEGORY_START_PUNCTUATION = 20; const CHAR_CATEGORY_END_PUNCTUATION = 21; const CHAR_CATEGORY_CONNECTOR_PUNCTUATION = 22;
    const CHAR_CATEGORY_OTHER_PUNCTUATION = 23; const CHAR_CATEGORY_MATH_SYMBOL = 24; const CHAR_CATEGORY_CURRENCY_SYMBOL = 25; const CHAR_CATEGORY_MODIFIER_SYMBOL = 26; const CHAR_CATEGORY_OTHER_SYMBOL = 27;
    const CHAR_CATEGORY_INITIAL_PUNCTUATION = 28; const CHAR_CATEGORY_FINAL_PUNCTUATION = 29; const CHAR_CATEGORY_CHAR_CATEGORY_COUNT = 30; const CHAR_DIRECTION_LEFT_TO_RIGHT = 0; const CHAR_DIRECTION_RIGHT_TO_LEFT = 1;
    const CHAR_DIRECTION_EUROPEAN_NUMBER = 2; const CHAR_DIRECTION_EUROPEAN_NUMBER_SEPARATOR = 3; const CHAR_DIRECTION_EUROPEAN_NUMBER_TERMINATOR = 4; const CHAR_DIRECTION_ARABIC_NUMBER = 5; const CHAR_DIRECTION_COMMON_NUMBER_SEPARATOR = 6;
    const CHAR_DIRECTION_BLOCK_SEPARATOR = 7; const CHAR_DIRECTION_SEGMENT_SEPARATOR = 8; const CHAR_DIRECTION_WHITE_SPACE_NEUTRAL = 9; const CHAR_DIRECTION_OTHER_NEUTRAL = 10; const CHAR_DIRECTION_LEFT_TO_RIGHT_EMBEDDING = 11;
    const CHAR_DIRECTION_LEFT_TO_RIGHT_OVERRIDE = 12; const CHAR_DIRECTION_RIGHT_TO_LEFT_ARABIC = 13; const CHAR_DIRECTION_RIGHT_TO_LEFT_EMBEDDING = 14; const CHAR_DIRECTION_RIGHT_TO_LEFT_OVERRIDE = 15; const CHAR_DIRECTION_POP_DIRECTIONAL_FORMAT = 16;
    const CHAR_DIRECTION_DIR_NON_SPACING_MARK = 17; const CHAR_DIRECTION_BOUNDARY_NEUTRAL = 18; const CHAR_DIRECTION_FIRST_STRONG_ISOLATE = 19; const CHAR_DIRECTION_LEFT_TO_RIGHT_ISOLATE = 20; const CHAR_DIRECTION_RIGHT_TO_LEFT_ISOLATE = 21;
    const CHAR_DIRECTION_POP_DIRECTIONAL_ISOLATE = 22; const CHAR_DIRECTION_CHAR_DIRECTION_COUNT = 23; const BLOCK_CODE_NO_BLOCK = 0; const BLOCK_CODE_BASIC_LATIN = 1; const BLOCK_CODE_LATIN_1_SUPPLEMENT = 2;
    const BLOCK_CODE_LATIN_EXTENDED_A = 3; const BLOCK_CODE_LATIN_EXTENDED_B = 4; const BLOCK_CODE_IPA_EXTENSIONS = 5; const BLOCK_CODE_SPACING_MODIFIER_LETTERS = 6; const BLOCK_CODE_COMBINING_DIACRITICAL_MARKS = 7;
    const BLOCK_CODE_GREEK = 8; const BLOCK_CODE_CYRILLIC = 9; const BLOCK_CODE_ARMENIAN = 10; const BLOCK_CODE_HEBREW = 11; const BLOCK_CODE_ARABIC = 12;
    const BLOCK_CODE_SYRIAC = 13; const BLOCK_CODE_THAANA = 14; const BLOCK_CODE_DEVANAGARI = 15; const BLOCK_CODE_BENGALI = 16; const BLOCK_CODE_GURMUKHI = 17;
    const BLOCK_CODE_GUJARATI = 18; const BLOCK_CODE_ORIYA = 19; const BLOCK_CODE_TAMIL = 20; const BLOCK_CODE_TELUGU = 21; const BLOCK_CODE_KANNADA = 22;
    const BLOCK_CODE_MALAYALAM = 23; const BLOCK_CODE_SINHALA = 24; const BLOCK_CODE_THAI = 25; const BLOCK_CODE_LAO = 26; const BLOCK_CODE_TIBETAN = 27;
    const BLOCK_CODE_MYANMAR = 28; const BLOCK_CODE_GEORGIAN = 29; const BLOCK_CODE_HANGUL_JAMO = 30; const BLOCK_CODE_ETHIOPIC = 31; const BLOCK_CODE_CHEROKEE = 32;
    const BLOCK_CODE_UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS = 33; const BLOCK_CODE_OGHAM = 34; const BLOCK_CODE_RUNIC = 35; const BLOCK_CODE_KHMER = 36; const BLOCK_CODE_MONGOLIAN = 37;
    const BLOCK_CODE_LATIN_EXTENDED_ADDITIONAL = 38; const BLOCK_CODE_GREEK_EXTENDED = 39; const BLOCK_CODE_GENERAL_PUNCTUATION = 40; const BLOCK_CODE_SUPERSCRIPTS_AND_SUBSCRIPTS = 41; const BLOCK_CODE_CURRENCY_SYMBOLS = 42;
    const BLOCK_CODE_COMBINING_MARKS_FOR_SYMBOLS = 43; const BLOCK_CODE_LETTERLIKE_SYMBOLS = 44; const BLOCK_CODE_NUMBER_FORMS = 45; const BLOCK_CODE_ARROWS = 46; const BLOCK_CODE_MATHEMATICAL_OPERATORS = 47;
    const BLOCK_CODE_MISCELLANEOUS_TECHNICAL = 48; const BLOCK_CODE_CONTROL_PICTURES = 49; const BLOCK_CODE_OPTICAL_CHARACTER_RECOGNITION = 50; const BLOCK_CODE_ENCLOSED_ALPHANUMERICS = 51; const BLOCK_CODE_BOX_DRAWING = 52;
    const BLOCK_CODE_BLOCK_ELEMENTS = 53; const BLOCK_CODE_GEOMETRIC_SHAPES = 54; const BLOCK_CODE_MISCELLANEOUS_SYMBOLS = 55; const BLOCK_CODE_DINGBATS = 56; const BLOCK_CODE_BRAILLE_PATTERNS = 57;
    const BLOCK_CODE_CJK_RADICALS_SUPPLEMENT = 58; const BLOCK_CODE_KANGXI_RADICALS = 59; const BLOCK_CODE_IDEOGRAPHIC_DESCRIPTION_CHARACTERS = 60; const BLOCK_CODE_CJK_SYMBOLS_AND_PUNCTUATION = 61; const BLOCK_CODE_HIRAGANA = 62;
    const BLOCK_CODE_KATAKANA = 63; const BLOCK_CODE_BOPOMOFO = 64; const BLOCK_CODE_HANGUL_COMPATIBILITY_JAMO = 65; const BLOCK_CODE_KANBUN = 66; const BLOCK_CODE_BOPOMOFO_EXTENDED = 67;
    const BLOCK_CODE_ENCLOSED_CJK_LETTERS_AND_MONTHS = 68; const BLOCK_CODE_CJK_COMPATIBILITY = 69; const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_A = 70; const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS = 71; const BLOCK_CODE_YI_SYLLABLES = 72;
    const BLOCK_CODE_YI_RADICALS = 73; const BLOCK_CODE_HANGUL_SYLLABLES = 74; const BLOCK_CODE_HIGH_SURROGATES = 75; const BLOCK_CODE_HIGH_PRIVATE_USE_SURROGATES = 76; const BLOCK_CODE_LOW_SURROGATES = 77;
    const BLOCK_CODE_PRIVATE_USE_AREA = 78; const BLOCK_CODE_PRIVATE_USE = 78; const BLOCK_CODE_CJK_COMPATIBILITY_IDEOGRAPHS = 79; const BLOCK_CODE_ALPHABETIC_PRESENTATION_FORMS = 80; const BLOCK_CODE_ARABIC_PRESENTATION_FORMS_A = 81;
    const BLOCK_CODE_COMBINING_HALF_MARKS = 82; const BLOCK_CODE_CJK_COMPATIBILITY_FORMS = 83; const BLOCK_CODE_SMALL_FORM_VARIANTS = 84; const BLOCK_CODE_ARABIC_PRESENTATION_FORMS_B = 85; const BLOCK_CODE_SPECIALS = 86;
    const BLOCK_CODE_HALFWIDTH_AND_FULLWIDTH_FORMS = 87; const BLOCK_CODE_OLD_ITALIC = 88; const BLOCK_CODE_GOTHIC = 89; const BLOCK_CODE_DESERET = 90; const BLOCK_CODE_BYZANTINE_MUSICAL_SYMBOLS = 91;
    const BLOCK_CODE_MUSICAL_SYMBOLS = 92; const BLOCK_CODE_MATHEMATICAL_ALPHANUMERIC_SYMBOLS = 93; const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_B = 94; const BLOCK_CODE_CJK_COMPATIBILITY_IDEOGRAPHS_SUPPLEMENT = 95; const BLOCK_CODE_TAGS = 96;
    const BLOCK_CODE_CYRILLIC_SUPPLEMENT = 97; const BLOCK_CODE_CYRILLIC_SUPPLEMENTARY = 97; const BLOCK_CODE_TAGALOG = 98; const BLOCK_CODE_HANUNOO = 99; const BLOCK_CODE_BUHID = 100;
    const BLOCK_CODE_TAGBANWA = 101; const BLOCK_CODE_MISCELLANEOUS_MATHEMATICAL_SYMBOLS_A = 102; const BLOCK_CODE_SUPPLEMENTAL_ARROWS_A = 103; const BLOCK_CODE_SUPPLEMENTAL_ARROWS_B = 104; const BLOCK_CODE_MISCELLANEOUS_MATHEMATICAL_SYMBOLS_B = 105;
    const BLOCK_CODE_SUPPLEMENTAL_MATHEMATICAL_OPERATORS = 106; const BLOCK_CODE_KATAKANA_PHONETIC_EXTENSIONS = 107; const BLOCK_CODE_VARIATION_SELECTORS = 108; const BLOCK_CODE_SUPPLEMENTARY_PRIVATE_USE_AREA_A = 109; const BLOCK_CODE_SUPPLEMENTARY_PRIVATE_USE_AREA_B = 110;
    const BLOCK_CODE_LIMBU = 111; const BLOCK_CODE_TAI_LE = 112; const BLOCK_CODE_KHMER_SYMBOLS = 113; const BLOCK_CODE_PHONETIC_EXTENSIONS = 114; const BLOCK_CODE_MISCELLANEOUS_SYMBOLS_AND_ARROWS = 115;
    const BLOCK_CODE_YIJING_HEXAGRAM_SYMBOLS = 116; const BLOCK_CODE_LINEAR_B_SYLLABARY = 117; const BLOCK_CODE_LINEAR_B_IDEOGRAMS = 118; const BLOCK_CODE_AEGEAN_NUMBERS = 119; const BLOCK_CODE_UGARITIC = 120;
    const BLOCK_CODE_SHAVIAN = 121; const BLOCK_CODE_OSMANYA = 122; const BLOCK_CODE_CYPRIOT_SYLLABARY = 123; const BLOCK_CODE_TAI_XUAN_JING_SYMBOLS = 124; const BLOCK_CODE_VARIATION_SELECTORS_SUPPLEMENT = 125;
    const BLOCK_CODE_ANCIENT_GREEK_MUSICAL_NOTATION = 126; const BLOCK_CODE_ANCIENT_GREEK_NUMBERS = 127; const BLOCK_CODE_ARABIC_SUPPLEMENT = 128; const BLOCK_CODE_BUGINESE = 129; const BLOCK_CODE_CJK_STROKES = 130;
    const BLOCK_CODE_COMBINING_DIACRITICAL_MARKS_SUPPLEMENT = 131; const BLOCK_CODE_COPTIC = 132; const BLOCK_CODE_ETHIOPIC_EXTENDED = 133; const BLOCK_CODE_ETHIOPIC_SUPPLEMENT = 134; const BLOCK_CODE_GEORGIAN_SUPPLEMENT = 135;
    const BLOCK_CODE_GLAGOLITIC = 136; const BLOCK_CODE_KHAROSHTHI = 137; const BLOCK_CODE_MODIFIER_TONE_LETTERS = 138; const BLOCK_CODE_NEW_TAI_LUE = 139; const BLOCK_CODE_OLD_PERSIAN = 140;
    const BLOCK_CODE_PHONETIC_EXTENSIONS_SUPPLEMENT = 141; const BLOCK_CODE_SUPPLEMENTAL_PUNCTUATION = 142; const BLOCK_CODE_SYLOTI_NAGRI = 143; const BLOCK_CODE_TIFINAGH = 144; const BLOCK_CODE_VERTICAL_FORMS = 145;
    const BLOCK_CODE_NKO = 146; const BLOCK_CODE_BALINESE = 147; const BLOCK_CODE_LATIN_EXTENDED_C = 148; const BLOCK_CODE_LATIN_EXTENDED_D = 149; const BLOCK_CODE_PHAGS_PA = 150;
    const BLOCK_CODE_PHOENICIAN = 151; const BLOCK_CODE_CUNEIFORM = 152; const BLOCK_CODE_CUNEIFORM_NUMBERS_AND_PUNCTUATION = 153; const BLOCK_CODE_COUNTING_ROD_NUMERALS = 154; const BLOCK_CODE_SUNDANESE = 155;
    const BLOCK_CODE_LEPCHA = 156; const BLOCK_CODE_OL_CHIKI = 157; const BLOCK_CODE_CYRILLIC_EXTENDED_A = 158; const BLOCK_CODE_VAI = 159; const BLOCK_CODE_CYRILLIC_EXTENDED_B = 160;
    const BLOCK_CODE_SAURASHTRA = 161; const BLOCK_CODE_KAYAH_LI = 162; const BLOCK_CODE_REJANG = 163; const BLOCK_CODE_CHAM = 164; const BLOCK_CODE_ANCIENT_SYMBOLS = 165;
    const BLOCK_CODE_PHAISTOS_DISC = 166; const BLOCK_CODE_LYCIAN = 167; const BLOCK_CODE_CARIAN = 168; const BLOCK_CODE_LYDIAN = 169; const BLOCK_CODE_MAHJONG_TILES = 170;
    const BLOCK_CODE_DOMINO_TILES = 171; const BLOCK_CODE_SAMARITAN = 172; const BLOCK_CODE_UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS_EXTENDED = 173; const BLOCK_CODE_TAI_THAM = 174; const BLOCK_CODE_VEDIC_EXTENSIONS = 175;
    const BLOCK_CODE_LISU = 176; const BLOCK_CODE_BAMUM = 177; const BLOCK_CODE_COMMON_INDIC_NUMBER_FORMS = 178; const BLOCK_CODE_DEVANAGARI_EXTENDED = 179; const BLOCK_CODE_HANGUL_JAMO_EXTENDED_A = 180;
    const BLOCK_CODE_JAVANESE = 181; const BLOCK_CODE_MYANMAR_EXTENDED_A = 182; const BLOCK_CODE_TAI_VIET = 183; const BLOCK_CODE_MEETEI_MAYEK = 184; const BLOCK_CODE_HANGUL_JAMO_EXTENDED_B = 185;
    const BLOCK_CODE_IMPERIAL_ARAMAIC = 186; const BLOCK_CODE_OLD_SOUTH_ARABIAN = 187; const BLOCK_CODE_AVESTAN = 188; const BLOCK_CODE_INSCRIPTIONAL_PARTHIAN = 189; const BLOCK_CODE_INSCRIPTIONAL_PAHLAVI = 190;
    const BLOCK_CODE_OLD_TURKIC = 191; const BLOCK_CODE_RUMI_NUMERAL_SYMBOLS = 192; const BLOCK_CODE_KAITHI = 193; const BLOCK_CODE_EGYPTIAN_HIEROGLYPHS = 194; const BLOCK_CODE_ENCLOSED_ALPHANUMERIC_SUPPLEMENT = 195;
    const BLOCK_CODE_ENCLOSED_IDEOGRAPHIC_SUPPLEMENT = 196; const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_C = 197; const BLOCK_CODE_MANDAIC = 198; const BLOCK_CODE_BATAK = 199; const BLOCK_CODE_ETHIOPIC_EXTENDED_A = 200;
    const BLOCK_CODE_BRAHMI = 201; const BLOCK_CODE_BAMUM_SUPPLEMENT = 202; const BLOCK_CODE_KANA_SUPPLEMENT = 203; const BLOCK_CODE_PLAYING_CARDS = 204; const BLOCK_CODE_MISCELLANEOUS_SYMBOLS_AND_PICTOGRAPHS = 205;
    const BLOCK_CODE_EMOTICONS = 206; const BLOCK_CODE_TRANSPORT_AND_MAP_SYMBOLS = 207; const BLOCK_CODE_ALCHEMICAL_SYMBOLS = 208; const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_D = 209; const BLOCK_CODE_ARABIC_EXTENDED_A = 210;
    const BLOCK_CODE_ARABIC_MATHEMATICAL_ALPHABETIC_SYMBOLS = 211; const BLOCK_CODE_CHAKMA = 212; const BLOCK_CODE_MEETEI_MAYEK_EXTENSIONS = 213; const BLOCK_CODE_MEROITIC_CURSIVE = 214; const BLOCK_CODE_MEROITIC_HIEROGLYPHS = 215;
    const BLOCK_CODE_MIAO = 216; const BLOCK_CODE_SHARADA = 217; const BLOCK_CODE_SORA_SOMPENG = 218; const BLOCK_CODE_SUNDANESE_SUPPLEMENT = 219; const BLOCK_CODE_TAKRI = 220;
    const BLOCK_CODE_BASSA_VAH = 221; const BLOCK_CODE_CAUCASIAN_ALBANIAN = 222; const BLOCK_CODE_COPTIC_EPACT_NUMBERS = 223; const BLOCK_CODE_COMBINING_DIACRITICAL_MARKS_EXTENDED = 224; const BLOCK_CODE_DUPLOYAN = 225;
    const BLOCK_CODE_ELBASAN = 226; const BLOCK_CODE_GEOMETRIC_SHAPES_EXTENDED = 227; const BLOCK_CODE_GRANTHA = 228; const BLOCK_CODE_KHOJKI = 229; const BLOCK_CODE_KHUDAWADI = 230;
    const BLOCK_CODE_LATIN_EXTENDED_E = 231; const BLOCK_CODE_LINEAR_A = 232; const BLOCK_CODE_MAHAJANI = 233; const BLOCK_CODE_MANICHAEAN = 234; const BLOCK_CODE_MENDE_KIKAKUI = 235;
    const BLOCK_CODE_MODI = 236; const BLOCK_CODE_MRO = 237; const BLOCK_CODE_MYANMAR_EXTENDED_B = 238; const BLOCK_CODE_NABATAEAN = 239; const BLOCK_CODE_OLD_NORTH_ARABIAN = 240;
    const BLOCK_CODE_OLD_PERMIC = 241; const BLOCK_CODE_ORNAMENTAL_DINGBATS = 242; const BLOCK_CODE_PAHAWH_HMONG = 243; const BLOCK_CODE_PALMYRENE = 244; const BLOCK_CODE_PAU_CIN_HAU = 245;
    const BLOCK_CODE_PSALTER_PAHLAVI = 246; const BLOCK_CODE_SHORTHAND_FORMAT_CONTROLS = 247; const BLOCK_CODE_SIDDHAM = 248; const BLOCK_CODE_SINHALA_ARCHAIC_NUMBERS = 249; const BLOCK_CODE_SUPPLEMENTAL_ARROWS_C = 250;
    const BLOCK_CODE_TIRHUTA = 251; const BLOCK_CODE_WARANG_CITI = 252; const BLOCK_CODE_COUNT = 347; const BLOCK_CODE_INVALID_CODE = -1; const BPT_NONE = 0;
    const BPT_OPEN = 1; const BPT_CLOSE = 2; const BPT_COUNT = 3; const EA_NEUTRAL = 0; const EA_AMBIGUOUS = 1;
    const EA_HALFWIDTH = 2; const EA_FULLWIDTH = 3; const EA_NARROW = 4; const EA_WIDE = 5; const EA_COUNT = 6;
    const UNICODE_CHAR_NAME = 0; const UNICODE_10_CHAR_NAME = 1; const EXTENDED_CHAR_NAME = 2; const CHAR_NAME_ALIAS = 3; const CHAR_NAME_CHOICE_COUNT = 4;
    const SHORT_PROPERTY_NAME = 0; const LONG_PROPERTY_NAME = 1; const PROPERTY_NAME_CHOICE_COUNT = 2; const DT_NONE = 0; const DT_CANONICAL = 1;
    const DT_COMPAT = 2; const DT_CIRCLE = 3; const DT_FINAL = 4; const DT_FONT = 5; const DT_FRACTION = 6;
    const DT_INITIAL = 7; const DT_ISOLATED = 8; const DT_MEDIAL = 9; const DT_NARROW = 10; const DT_NOBREAK = 11;
    const DT_SMALL = 12; const DT_SQUARE = 13; const DT_SUB = 14; const DT_SUPER = 15; const DT_VERTICAL = 16;
    const DT_WIDE = 17; const DT_COUNT = 18; const JT_NON_JOINING = 0; const JT_JOIN_CAUSING = 1; const JT_DUAL_JOINING = 2;
    const JT_LEFT_JOINING = 3; const JT_RIGHT_JOINING = 4; const JT_TRANSPARENT = 5; const JT_COUNT = 6; const JG_NO_JOINING_GROUP = 0;
    const JG_AIN = 1; const JG_ALAPH = 2; const JG_ALEF = 3; const JG_BEH = 4; const JG_BETH = 5;
    const JG_DAL = 6; const JG_DALATH_RISH = 7; const JG_E = 8; const JG_FEH = 9; const JG_FINAL_SEMKATH = 10;
    const JG_GAF = 11; const JG_GAMAL = 12; const JG_HAH = 13; const JG_TEH_MARBUTA_GOAL = 14; const JG_HAMZA_ON_HEH_GOAL = 14;
    const JG_HE = 15; const JG_HEH = 16; const JG_HEH_GOAL = 17; const JG_HETH = 18; const JG_KAF = 19;
    const JG_KAPH = 20; const JG_KNOTTED_HEH = 21; const JG_LAM = 22; const JG_LAMADH = 23; const JG_MEEM = 24;
    const JG_MIM = 25; const JG_NOON = 26; const JG_NUN = 27; const JG_PE = 28; const JG_QAF = 29;
    const JG_QAPH = 30; const JG_REH = 31; const JG_REVERSED_PE = 32; const JG_SAD = 33; const JG_SADHE = 34;
    const JG_SEEN = 35; const JG_SEMKATH = 36; const JG_SHIN = 37; const JG_SWASH_KAF = 38; const JG_SYRIAC_WAW = 39;
    const JG_TAH = 40; const JG_TAW = 41; const JG_TEH_MARBUTA = 42; const JG_TETH = 43; const JG_WAW = 44;
    const JG_YEH = 45; const JG_YEH_BARREE = 46; const JG_YEH_WITH_TAIL = 47; const JG_YUDH = 48; const JG_YUDH_HE = 49;
    const JG_ZAIN = 50; const JG_FE = 51; const JG_KHAPH = 52; const JG_ZHAIN = 53; const JG_BURUSHASKI_YEH_BARREE = 54;
    const JG_FARSI_YEH = 55; const JG_NYA = 56; const JG_ROHINGYA_YEH = 57; const JG_MANICHAEAN_ALEPH = 58; const JG_MANICHAEAN_AYIN = 59;
    const JG_MANICHAEAN_BETH = 60; const JG_MANICHAEAN_DALETH = 61; const JG_MANICHAEAN_DHAMEDH = 62; const JG_MANICHAEAN_FIVE = 63; const JG_MANICHAEAN_GIMEL = 64;
    const JG_MANICHAEAN_HETH = 65; const JG_MANICHAEAN_HUNDRED = 66; const JG_MANICHAEAN_KAPH = 67; const JG_MANICHAEAN_LAMEDH = 68; const JG_MANICHAEAN_MEM = 69;
    const JG_MANICHAEAN_NUN = 70; const JG_MANICHAEAN_ONE = 71; const JG_MANICHAEAN_PE = 72; const JG_MANICHAEAN_QOPH = 73; const JG_MANICHAEAN_RESH = 74;
    const JG_MANICHAEAN_SADHE = 75; const JG_MANICHAEAN_SAMEKH = 76; const JG_MANICHAEAN_TAW = 77; const JG_MANICHAEAN_TEN = 78; const JG_MANICHAEAN_TETH = 79;
    const JG_MANICHAEAN_THAMEDH = 80; const JG_MANICHAEAN_TWENTY = 81; const JG_MANICHAEAN_WAW = 82; const JG_MANICHAEAN_YODH = 83; const JG_MANICHAEAN_ZAYIN = 84;
    const JG_STRAIGHT_WAW = 85; const JG_COUNT = 106; const GCB_OTHER = 0; const GCB_CONTROL = 1; const GCB_CR = 2;
    const GCB_EXTEND = 3; const GCB_L = 4; const GCB_LF = 5; const GCB_LV = 6; const GCB_LVT = 7;
    const GCB_T = 8; const GCB_V = 9; const GCB_SPACING_MARK = 10; const GCB_PREPEND = 11; const GCB_REGIONAL_INDICATOR = 12;
    const GCB_COUNT = 18; const WB_OTHER = 0; const WB_ALETTER = 1; const WB_FORMAT = 2; const WB_KATAKANA = 3;
    const WB_MIDLETTER = 4; const WB_MIDNUM = 5; const WB_NUMERIC = 6; const WB_EXTENDNUMLET = 7; const WB_CR = 8;
    const WB_EXTEND = 9; const WB_LF = 10; const WB_MIDNUMLET = 11; const WB_NEWLINE = 12; const WB_REGIONAL_INDICATOR = 13;
    const WB_HEBREW_LETTER = 14; const WB_SINGLE_QUOTE = 15; const WB_DOUBLE_QUOTE = 16; const WB_COUNT = 23; const SB_OTHER = 0;
    const SB_ATERM = 1; const SB_CLOSE = 2; const SB_FORMAT = 3; const SB_LOWER = 4; const SB_NUMERIC = 5;
    const SB_OLETTER = 6; const SB_SEP = 7; const SB_SP = 8; const SB_STERM = 9; const SB_UPPER = 10;
    const SB_CR = 11; const SB_EXTEND = 12; const SB_LF = 13; const SB_SCONTINUE = 14; const SB_COUNT = 15;
    const LB_UNKNOWN = 0; const LB_AMBIGUOUS = 1; const LB_ALPHABETIC = 2; const LB_BREAK_BOTH = 3; const LB_BREAK_AFTER = 4;
    const LB_BREAK_BEFORE = 5; const LB_MANDATORY_BREAK = 6; const LB_CONTINGENT_BREAK = 7; const LB_CLOSE_PUNCTUATION = 8; const LB_COMBINING_MARK = 9;
    const LB_CARRIAGE_RETURN = 10; const LB_EXCLAMATION = 11; const LB_GLUE = 12; const LB_HYPHEN = 13; const LB_IDEOGRAPHIC = 14;
    const LB_INSEPARABLE = 15; const LB_INSEPERABLE = 15; const LB_INFIX_NUMERIC = 16; const LB_LINE_FEED = 17; const LB_NONSTARTER = 18;
    const LB_NUMERIC = 19; const LB_OPEN_PUNCTUATION = 20; const LB_POSTFIX_NUMERIC = 21; const LB_PREFIX_NUMERIC = 22; const LB_QUOTATION = 23;
    const LB_COMPLEX_CONTEXT = 24; const LB_SURROGATE = 25; const LB_SPACE = 26; const LB_BREAK_SYMBOLS = 27; const LB_ZWSPACE = 28;
    const LB_NEXT_LINE = 29; const LB_WORD_JOINER = 30; const LB_H2 = 31; const LB_H3 = 32; const LB_JL = 33;
    const LB_JT = 34; const LB_JV = 35; const LB_CLOSE_PARENTHESIS = 36; const LB_CONDITIONAL_JAPANESE_STARTER = 37; const LB_HEBREW_LETTER = 38;
    const LB_REGIONAL_INDICATOR = 39; const LB_COUNT = 49; const NT_NONE = 0; const NT_DECIMAL = 1; const NT_DIGIT = 2;
    const NT_NUMERIC = 3; const NT_COUNT = 4; const HST_NOT_APPLICABLE = 0; const HST_LEADING_JAMO = 1; const HST_VOWEL_JAMO = 2;
    const HST_TRAILING_JAMO = 3; const HST_LV_SYLLABLE = 4; const HST_LVT_SYLLABLE = 5; const HST_COUNT = 6; const FOLD_CASE_DEFAULT = 0;
    const FOLD_CASE_EXCLUDE_SPECIAL_I = 1;

    // convert_cp's failure goes through intl_error_set_custom_msg, so
    // intl.error_level / intl.use_exceptions apply to it as well.
    public static function __cp($fn, $codepoint) {
        $c = __ichar_cp($fn, $codepoint);
        if ($c === null) { [$code, $msg] = __intl_err_get(); __intl_err($code, $msg); }
        return $c;
    }
    public static function __op($fn, $op, $codepoint, $arg) {
        // Fast path: an in-range int needs no conversion nor error handling.
        if (is_int($codepoint) && $codepoint >= 0 && $codepoint <= 0x10FFFF) { return __ichar($op, $codepoint, $arg); }
        $c = self::__cp('IntlChar::' . $fn, $codepoint);
        if ($c === null) { return null; }
        $r = __ichar($op, $c, $arg);
        // The case/mirror mappings answer in the argument's form.
        return ($op >= 50 && $op <= 55 && is_string($codepoint)) ? __ichar_chr($r) : $r;
    }
    public static function isalnum(int|string $codepoint): ?bool { return self::__op('isalnum', 0, $codepoint, 0); }
    public static function isalpha(int|string $codepoint): ?bool { return self::__op('isalpha', 1, $codepoint, 0); }
    public static function isbase(int|string $codepoint): ?bool { return self::__op('isbase', 2, $codepoint, 0); }
    public static function isblank(int|string $codepoint): ?bool { return self::__op('isblank', 3, $codepoint, 0); }
    public static function iscntrl(int|string $codepoint): ?bool { return self::__op('iscntrl', 4, $codepoint, 0); }
    public static function isdefined(int|string $codepoint): ?bool { return self::__op('isdefined', 5, $codepoint, 0); }
    public static function isdigit(int|string $codepoint): ?bool { return self::__op('isdigit', 6, $codepoint, 0); }
    public static function isgraph(int|string $codepoint): ?bool { return self::__op('isgraph', 7, $codepoint, 0); }
    public static function isIDIgnorable(int|string $codepoint): ?bool { return self::__op('isIDIgnorable', 8, $codepoint, 0); }
    public static function isIDPart(int|string $codepoint): ?bool { return self::__op('isIDPart', 9, $codepoint, 0); }
    public static function isIDStart(int|string $codepoint): ?bool { return self::__op('isIDStart', 10, $codepoint, 0); }
    public static function isISOControl(int|string $codepoint): ?bool { return self::__op('isISOControl', 11, $codepoint, 0); }
    public static function isJavaIDPart(int|string $codepoint): ?bool { return self::__op('isJavaIDPart', 12, $codepoint, 0); }
    public static function isJavaIDStart(int|string $codepoint): ?bool { return self::__op('isJavaIDStart', 13, $codepoint, 0); }
    public static function isJavaSpaceChar(int|string $codepoint): ?bool { return self::__op('isJavaSpaceChar', 14, $codepoint, 0); }
    public static function islower(int|string $codepoint): ?bool { return self::__op('islower', 15, $codepoint, 0); }
    public static function isMirrored(int|string $codepoint): ?bool { return self::__op('isMirrored', 16, $codepoint, 0); }
    public static function isprint(int|string $codepoint): ?bool { return self::__op('isprint', 17, $codepoint, 0); }
    public static function ispunct(int|string $codepoint): ?bool { return self::__op('ispunct', 18, $codepoint, 0); }
    public static function isspace(int|string $codepoint): ?bool { return self::__op('isspace', 19, $codepoint, 0); }
    public static function istitle(int|string $codepoint): ?bool { return self::__op('istitle', 20, $codepoint, 0); }
    public static function isUAlphabetic(int|string $codepoint): ?bool { return self::__op('isUAlphabetic', 21, $codepoint, 0); }
    public static function isULowercase(int|string $codepoint): ?bool { return self::__op('isULowercase', 22, $codepoint, 0); }
    public static function isupper(int|string $codepoint): ?bool { return self::__op('isupper', 23, $codepoint, 0); }
    public static function isUUppercase(int|string $codepoint): ?bool { return self::__op('isUUppercase', 24, $codepoint, 0); }
    public static function isUWhiteSpace(int|string $codepoint): ?bool { return self::__op('isUWhiteSpace', 25, $codepoint, 0); }
    public static function isWhitespace(int|string $codepoint): ?bool { return self::__op('isWhitespace', 26, $codepoint, 0); }
    public static function isxdigit(int|string $codepoint): ?bool { return self::__op('isxdigit', 27, $codepoint, 0); }
    public static function hasBinaryProperty(int|string $codepoint, int $property): ?bool { return self::__op('hasBinaryProperty', 40, $codepoint, $property); }
    public static function charDigitValue(int|string $codepoint): ?int { return self::__op('charDigitValue', 41, $codepoint, 0); }
    public static function charDirection(int|string $codepoint): ?int { return self::__op('charDirection', 42, $codepoint, 0); }
    public static function charType(int|string $codepoint): ?int { return self::__op('charType', 43, $codepoint, 0); }
    public static function getBlockCode(int|string $codepoint): ?int { return self::__op('getBlockCode', 44, $codepoint, 0); }
    public static function getCombiningClass(int|string $codepoint): ?int { return self::__op('getCombiningClass', 45, $codepoint, 0); }
    public static function getIntPropertyValue(int|string $codepoint, int $property): ?int { return self::__op('getIntPropertyValue', 46, $codepoint, $property); }
    public static function digit(int|string $codepoint, int $base = 10): int|false|null {
        $r = self::__op('digit', 47, $codepoint, $base);
        if ($r === false) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, 'IntlChar::digit(): Invalid digit'); }
        return $r;
    }
    public static function tolower(int|string $codepoint): string|int|null { return self::__op('tolower', 50, $codepoint, 0); }
    public static function toupper(int|string $codepoint): string|int|null { return self::__op('toupper', 51, $codepoint, 0); }
    public static function totitle(int|string $codepoint): string|int|null { return self::__op('totitle', 52, $codepoint, 0); }
    public static function foldCase(int|string $codepoint, int $options = IntlChar::FOLD_CASE_DEFAULT): string|int|null { return self::__op('foldCase', 53, $codepoint, $options); }
    public static function charMirror(int|string $codepoint): string|int|null { return self::__op('charMirror', 54, $codepoint, 0); }
    public static function getBidiPairedBracket(int|string $codepoint): string|int|null { return self::__op('getBidiPairedBracket', 55, $codepoint, 0); }
    public static function charName(int|string $codepoint, int $type = IntlChar::UNICODE_CHAR_NAME): ?string {
        $r = self::__op('charName', 60, $codepoint, $type);
        if ($r === false) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, 'IntlChar::charName(): Failure getting character name'); return null; }
        return $r;
    }
    public static function getFC_NFKC_Closure(int|string $codepoint): ?string {
        $r = self::__op('getFC_NFKC_Closure', 61, $codepoint, 0);
        // INTL_CHECK_STATUS after a non-empty closure: the code drops to zero.
        if ($r !== null && $r !== '') { __intl_err_raw(0, null); }
        return $r;
    }
    public static function getNumericValue(int|string $codepoint): ?float { return self::__op('getNumericValue', 62, $codepoint, 0); }
    public static function charAge(int|string $codepoint): ?array { return self::__op('charAge', 63, $codepoint, 0); }
    public static function chr(int|string $codepoint): ?string {
        $c = self::__cp('IntlChar::chr', $codepoint);
        return $c === null ? null : __ichar_chr($c);
    }
    public static function ord(int|string $character): ?int { return self::__cp('IntlChar::ord', $character); }
    public static function charFromName(string $name, int $type = IntlChar::UNICODE_CHAR_NAME): ?int {
        return __ichar_from_name($name, $type);
    }
    public static function forDigit(int $digit, int $base = 10): int { return __ichar_prop(0, $digit, $base, 0, ''); }
    public static function getIntPropertyMaxValue(int $property): int { return __ichar_prop(1, $property, 0, 0, ''); }
    public static function getIntPropertyMinValue(int $property): int { return __ichar_prop(2, $property, 0, 0, ''); }
    public static function getPropertyEnum(string $alias): int { return __ichar_prop(3, 0, 0, 0, $alias); }
    public static function getPropertyName(int $property, int $type = IntlChar::LONG_PROPERTY_NAME): string|false {
        $r = __ichar_prop(4, $property, $type, 0, '');
        if ($r === false) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, 'IntlChar::getPropertyName(): Failed to get property name'); }
        return $r;
    }
    public static function getPropertyValueEnum(int $property, string $name): int { return __ichar_prop(5, $property, 0, 0, $name); }
    public static function getPropertyValueName(int $property, int $value, int $type = IntlChar::LONG_PROPERTY_NAME): string|false {
        $r = __ichar_prop(6, $property, $value, $type, '');
        if ($r === false) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, 'IntlChar::getPropertyValueName(): Failed to get property name'); }
        return $r;
    }
    public static function getUnicodeVersion(): array { return __ichar_version(); }
    public static function enumCharTypes(callable $callback): void {
        foreach (__ichar_types() as [$s, $l, $t]) { $callback($s, $l, $t); }
    }
    public static function enumCharNames(int|string $start, int|string $end, callable $callback, int $type = IntlChar::UNICODE_CHAR_NAME): bool {
        $s = self::__cp('IntlChar::enumCharNames', $start);
        $e = $s === null ? null : self::__cp('IntlChar::enumCharNames', $end);
        if ($e === null) { return false; }
        for ($c = $s; $c < $e; $c++) {
            $n = __ichar(60, $c, $type);
            if ($n !== false && $n !== '') { $callback($c, $type, $n); }
        }
        return true;
    }
}

// grapheme_string.c (php 8.5.7): argument checks and ASCII fast paths here,
// the UTF-16 paths in ICU (__gr_*, php_types::icuio::graph). None of these
// reset the intl error.
function __gr_fail($fn, $r) {
    if ($r === -3) { throw new ValueError($fn . '(): Argument #3 ($offset) must be contained in argument #1 ($haystack)'); }
    __intl_err($r[0], $fn . '(): ' . $r[1]);
}
// OUTSIDE_STRING
function __gr_outside($fn, $offset, $len) {
    if ($offset <= -2147483648 || $offset > 2147483647 || ($offset < 0 ? -$offset > $len : $offset > $len)) {
        throw new ValueError($fn . '(): Argument #3 ($offset) must be contained in argument #1 ($haystack)');
    }
}
function __gr_path($fn, $n, $locale) {
    if (strpos($locale, "\0") !== false) { throw new ValueError("$fn(): Argument #$n (\$locale) must not contain any null bytes"); }
}
// grapheme_strpos_utf16: the grapheme position (or [pos, uchar pos]), false
// when not found or on error.
function __gr_pos($fn, $h, $n, $offset, $ci, $last, $locale, $pair = false) {
    $r = __gr_search($h, $n, $offset, $ci, $last, $locale);
    if ($r === -3 || is_string($r[1])) {
        __gr_fail($fn, $r);
        return $pair ? [-1, -1] : false;
    }
    if ($pair) { return $r; }
    return $r[0] >= 0 ? $r[0] : false;
}
function grapheme_strlen(string $string): int|false|null {
    if (__gr_ascii($string)) { return strlen($string); }
    $r = __gr_count($string);
    if (is_array($r)) { __gr_fail('grapheme_strlen', $r); return null; }
    return $r;
}
function grapheme_strpos(string $haystack, string $needle, int $offset = 0, string $locale = ""): int|false {
    __gr_path('grapheme_strpos', 4, $locale);
    __gr_outside('grapheme_strpos', $offset, strlen($haystack));
    if ($offset >= 0 && __gr_ascii($haystack)) { return strpos($haystack, $needle, $offset); }
    return __gr_pos('grapheme_strpos', $haystack, $needle, $offset, false, false, $locale);
}
function grapheme_stripos(string $haystack, string $needle, int $offset = 0, string $locale = ""): int|false {
    __gr_path('grapheme_stripos', 4, $locale);
    __gr_outside('grapheme_stripos', $offset, strlen($haystack));
    if (__gr_ascii($haystack)) {
        $p = strpos(strtolower($haystack), strtolower($needle), $offset >= 0 ? $offset : strlen($haystack) + $offset);
        if ($p !== false) { return $p; }
        if (__gr_ascii($needle)) { return false; }
    }
    return __gr_pos('grapheme_stripos', $haystack, $needle, $offset, true, false, $locale);
}
// grapheme_strrpos_ascii
function __gr_rpos_ascii($h, $n, $offset) {
    $hl = strlen($h);
    $nl = strlen($n);
    if ($offset >= 0) { $p = $offset; $e = $hl - $nl; }
    else { $p = 0; $e = $nl > -$offset ? $hl - $nl : $hl + $offset; }
    for (; $e >= $p; $e--) {
        if (substr($h, $e, $nl) === $n) { return $e - $p + ($offset > 0 ? $offset : 0); }
    }
    return -1;
}
function grapheme_strrpos(string $haystack, string $needle, int $offset = 0, string $locale = ""): int|false {
    __gr_path('grapheme_strrpos', 4, $locale);
    __gr_outside('grapheme_strrpos', $offset, strlen($haystack));
    if (__gr_ascii($haystack)) {
        $p = __gr_rpos_ascii($haystack, $needle, $offset);
        if ($p >= 0) { return $p; }
        if (__gr_ascii($needle)) { return false; }
    }
    return __gr_pos('grapheme_strrpos', $haystack, $needle, $offset, false, true, $locale);
}
function grapheme_strripos(string $haystack, string $needle, int $offset = 0, string $locale = ""): int|false {
    __gr_path('grapheme_strripos', 4, $locale);
    __gr_outside('grapheme_strripos', $offset, strlen($haystack));
    if (__gr_ascii($haystack)) {
        $p = __gr_rpos_ascii(strtolower($haystack), strtolower($needle), $offset);
        if ($p >= 0) { return $p; }
        if (__gr_ascii($needle)) { return false; }
    }
    return __gr_pos('grapheme_strripos', $haystack, $needle, $offset, true, true, $locale);
}
function grapheme_substr(string $string, int $offset, ?int $length = null, string $locale = ""): string|false {
    __gr_path('grapheme_substr', 4, $locale);
    if ($offset < -2147483648 || $offset > 2147483647) { throw new ValueError('grapheme_substr(): Argument #2 ($offset) is too large'); }
    if ($length === null) { $length = strlen($string); }
    if ($length < -2147483648 || $length > 2147483647) { throw new ValueError('grapheme_substr(): Argument #3 ($length) is too large'); }
    if (__gr_ascii($string)) {
        // grapheme_substr_ascii
        $len = strlen($string);
        $f = $offset;
        if ($f < 0) { $f = max(0, $len + $f); } elseif ($f > $len) { $f = $len; }
        if ($length < 0) { $length = max(0, ($len - $f) + $length); } elseif ($length > $len - $f) { $length = $len - $f; }
        return substr($string, $f, $length);
    }
    $r = __gr_substr($string, $offset, $length);
    if (is_array($r)) { __gr_fail('grapheme_substr', $r); return false; }
    return $r;
}
// U8_FWD_N: the byte offset $n code points in (php applies it to a UTF-16
// offset: the supplementary-plane quirk is php's).
function __gr_fwd($s, $n) {
    $i = 0;
    $len = strlen($s);
    while ($n-- > 0 && $i < $len) {
        $c = ord($s[$i]);
        $i += $c < 0xC0 ? 1 : ($c < 0xE0 ? 2 : ($c < 0xF0 ? 3 : 4));
    }
    return min($i, $len);
}
function __gr_strstr($fn, $haystack, $needle, $beforeNeedle, $locale, $ci) {
    __gr_path($fn, 4, $locale);
    if (!$ci) {
        $p = strpos($haystack, $needle);
        if ($p === false) { return false; }
        if (__gr_ascii($haystack)) { return $beforeNeedle ? substr($haystack, 0, $p) : substr($haystack, $p); }
    }
    $r = __gr_pos($fn, $haystack, $needle, 0, $ci, false, $locale, true);
    if ($r[0] < 0) { return false; }
    $b = __gr_fwd($haystack, $r[1]);
    return $beforeNeedle ? substr($haystack, 0, $b) : substr($haystack, $b);
}
function grapheme_strstr(string $haystack, string $needle, bool $beforeNeedle = false, string $locale = ""): string|false {
    return __gr_strstr('grapheme_strstr', $haystack, $needle, $beforeNeedle, $locale, false);
}
function grapheme_stristr(string $haystack, string $needle, bool $beforeNeedle = false, string $locale = ""): string|false {
    return __gr_strstr('grapheme_stristr', $haystack, $needle, $beforeNeedle, $locale, true);
}
function grapheme_levenshtein(string $string1, string $string2, int $insertion_cost = 1, int $replacement_cost = 1, int $deletion_cost = 1, string $locale = ""): int|false {
    __gr_path('grapheme_levenshtein', 6, $locale);
    foreach ([3 => ['insertion_cost', $insertion_cost], 4 => ['replacement_cost', $replacement_cost], 5 => ['deletion_cost', $deletion_cost]] as $n => [$name, $v]) {
        if ($v <= 0 || $v > 1073741823) {
            throw new ValueError("grapheme_levenshtein(): Argument #$n (\$$name) must be greater than 0 and less than or equal to 1073741823");
        }
    }
    $r = __gr_lev($string1, $string2, $insertion_cost, $replacement_cost, $deletion_cost, $locale);
    if (is_array($r)) { __gr_fail('grapheme_levenshtein', $r); return false; }
    return $r;
}

function grapheme_extract(string $haystack, int $size, int $type = GRAPHEME_EXTR_COUNT, int $offset = 0, &$next = null): string|false {
    // grapheme_string.c order: start normalised and stored in $next, then
    // the type, the start range and the size checks.
    if ($offset < 0) { $offset += strlen($haystack); }
    if (func_num_args() > 4) { $next = $offset; }
    if ($type < 0 || $type > 2) {
        throw new ValueError('grapheme_extract(): Argument #3 ($type) must be one of GRAPHEME_EXTR_COUNT, GRAPHEME_EXTR_MAXBYTES, or GRAPHEME_EXTR_MAXCHARS');
    }
    if ($offset > 2147483647 || $offset < 0 || $offset >= strlen($haystack)) {
        __intl_err(U_ILLEGAL_ARGUMENT_ERROR, 'grapheme_extract(): start not contained in string');
        return false;
    }
    if ($size < 0) { throw new ValueError('grapheme_extract(): Argument #2 ($size) must be greater than or equal to 0'); }
    if ($size > 2147483647) { throw new ValueError('grapheme_extract(): Argument #2 ($size) is too large'); }
    if ($size == 0) { return ''; }
    $r = __grapheme_extract($haystack, $size, $type, $offset);
    if (is_int($r)) {
        __intl_err(U_ILLEGAL_ARGUMENT_ERROR, 'grapheme_extract(): ' . ($r === 1 ? 'start not contained in string' : 'grapheme_extract: invalid input string'));
        return false;
    }
    $next = $r[1];
    return $r[0];
}

// Spoofchecker over uspoof_* (ICU >= 58: plain uspoof_open, ICU's default
// checks). Like ext/intl, an ICU failure in a check warns "(code) NAME" and
// answers true.
class Spoofchecker {
    const SINGLE_SCRIPT_CONFUSABLE = 1; const MIXED_SCRIPT_CONFUSABLE = 2; const WHOLE_SCRIPT_CONFUSABLE = 4;
    const ANY_CASE = 8; const SINGLE_SCRIPT = 16; const INVISIBLE = 32; const CHAR_LIMIT = 64;
    const ASCII = 268435456; const HIGHLY_RESTRICTIVE = 805306368; const MODERATELY_RESTRICTIVE = 1073741824;
    const MINIMALLY_RESTRICTIVE = 1342177280; const UNRESTRICTIVE = 1610612736;
    const SINGLE_SCRIPT_RESTRICTIVE = 536870912; const MIXED_NUMBERS = 128; const HIDDEN_OVERLAY = 256;
    const IGNORE_SPACE = 1; const CASE_INSENSITIVE = 2; const ADD_CASE_MAPPINGS = 4; const SIMPLE_CASE_INSENSITIVE = 6;

    private $__h = 0;

    public function __construct() {
        $this->__h = __spoof(0, 0, 0, 0);
        if ($this->__h === 0) { throw new IntlException('Spoofchecker::__construct(): spoofchecker: unable to open ICU Spoof Checker'); }
    }
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    public function __clone() { if ($this->__h === 0) { throw new Error('Cannot clone uninitialized SpoofChecker'); }
        $this->__h = __intl_clone($this->__h);
        if ($this->__h === 0) { throw new Error('Cannot clone object of class Spoofchecker'); }
    }
    public function __warn($fn) {
        $st = __intl_status();
        __warning_from_caller('Spoofchecker::' . $fn . '(): (' . $st . ') ' . intl_error_name($st));
    }
    public function isSuspicious(string $string, &$errorCode = null): bool { if ($this->__h === 0) { throw new Error('Found unconstructed Spoofchecker'); }
        $r = __spoof(1, $this->__h, $string, 0);
        if ($r === false) { $this->__warn('isSuspicious'); return true; }
        if (func_num_args() > 1) { $errorCode = $r; }
        return $r !== 0;
    }
    public function areConfusable(string $string1, string $string2, &$errorCode = null): bool { if ($this->__h === 0) { throw new Error('Found unconstructed Spoofchecker'); }
        $r = __spoof(2, $this->__h, $string1, $string2);
        if ($r === false) { $this->__warn('areConfusable'); return true; }
        if (func_num_args() > 2) { $errorCode = $r; }
        return $r !== 0;
    }
    public function setAllowedLocales(string $locales): void { if ($this->__h === 0) { throw new Error('Found unconstructed Spoofchecker'); }
        if (__spoof(4, $this->__h, $locales, 0) === false) { $this->__warn('setAllowedLocales'); }
    }
    public function setChecks(int $checks): void { if ($this->__h === 0) { throw new Error('Found unconstructed Spoofchecker'); }
        if (__spoof(3, $this->__h, $checks, 0) === false) { $this->__warn('setChecks'); }
    }
    public function setRestrictionLevel(int $level): void { if ($this->__h === 0) { throw new Error('Found unconstructed Spoofchecker'); }
        if (!in_array($level, [self::ASCII, self::SINGLE_SCRIPT_RESTRICTIVE, self::HIGHLY_RESTRICTIVE,
                               self::MODERATELY_RESTRICTIVE, self::MINIMALLY_RESTRICTIVE, self::UNRESTRICTIVE], true)) {
            throw new ValueError('Spoofchecker::setRestrictionLevel(): Argument #1 ($level) must be one of Spoofchecker::ASCII, Spoofchecker::SINGLE_SCRIPT_RESTRICTIVE, Spoofchecker::HIGHLY_RESTRICTIVE, Spoofchecker::MODERATELY_RESTRICTIVE, Spoofchecker::MINIMALLY_RESTRICTIVE, or Spoofchecker::UNRESTRICTIVE');
        }
        __spoof(5, $this->__h, $level, 0);
    }
    public function setAllowedChars(string $pattern, int $patternOptions = 0): void { if ($this->__h === 0) { throw new Error('Found unconstructed Spoofchecker'); }
        if (!in_array($patternOptions, [0, self::IGNORE_SPACE, self::CASE_INSENSITIVE, self::ADD_CASE_MAPPINGS,
                                        self::SIMPLE_CASE_INSENSITIVE, self::IGNORE_SPACE | self::CASE_INSENSITIVE,
                                        self::IGNORE_SPACE | self::ADD_CASE_MAPPINGS,
                                        self::IGNORE_SPACE | self::SIMPLE_CASE_INSENSITIVE], true)) {
            throw new ValueError('Spoofchecker::setAllowedChars(): Argument #2 ($patternOptions) must be a valid pattern option, 0 or (SpoofChecker::IGNORE_SPACE|(<none> or SpoofChecker::USET_CASE_INSENSITIVE or SpoofChecker::USET_ADD_CASE_MAPPINGS or SpoofChecker::USET_SIMPLE_CASE_INSENSITIVE))');
        }
        if (__spoof(6, $this->__h, $pattern, $patternOptions) === false) {
            throw new ValueError('Spoofchecker::setAllowedChars(): Argument #1 ($pattern) must be a valid regular expression character set pattern');
        }
    }
}

// MessageFormatter over icu::MessageFormat (the C++ shim behind __msgfmt).
// Argument conversion follows msgformat_helpers.cpp: the kind each argument
// takes comes from the pattern (0 string, 1 double, 2 int32, 3 int64, 4 date);
// arguments the pattern does not use pass through by PHP type. The static
// formatMessage/parseMessage keep ext/intl's global-error quirk: a creation
// failure replaces only the message, success clears only the code.
class MessageFormatter {
    private $__h = 0;
    private $__ec = 0;
    private $__em = '';
    private $__pat = '';
    private $__kinds = null;
    private $__tz = false;
    private static $__quiet = null;

    public function __construct(string $locale, string $pattern) {
        $fn = self::$__quiet ?? 'MessageFormatter::__construct';
        $quiet = self::$__quiet !== null;
        self::$__quiet = null;
        __intl_err(0, '');
        $h = $pattern === '' ? 0 : __msgfmt(0, 0, $pattern, $locale === '' ? Locale::__default() : $locale);
        $st = $pattern === '' ? U_ILLEGAL_ARGUMENT_ERROR : __intl_status();
        if ($h === 0) {
            $msg = $st === U_INVALID_CHAR_FOUND ? 'error converting pattern to UTF-16'
                : ($st === U_PATTERN_SYNTAX_ERROR ? 'pattern syntax error (' . __intl_pe_str() . ')' : 'message formatter creation failed');
            __intl_err($st, $fn . '(): ' . $msg);
            if (!$quiet) { throw new IntlException($fn . '(): ' . $msg); }
            return;
        }
        $this->__h = $h;
        $this->__pat = $pattern;
        $this->__ec = $st;
        if ($st !== 0) { __intl_err($st, ''); }
    }
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    public function __clone() { if ($this->__h === 0) { throw new Error('Cannot clone uninitialized MessageFormatter'); }
        $this->__h = __intl_clone($this->__h);
        if ($this->__h === 0) { throw new Error('Cannot clone object of class MessageFormatter'); }
    }
    public static function create(string $locale, string $pattern): ?MessageFormatter {
        return self::__create('MessageFormatter::create', $locale, $pattern);
    }
    public static function __create($fn, $locale, $pattern) {
        self::$__quiet = $fn;
        $m = new MessageFormatter($locale, $pattern);
        return $m->__h === 0 ? null : $m;
    }
    public function __reset() { $this->__ec = 0; $this->__em = ''; __intl_err(0, ''); }
    public function __fail($fn, $msg, $code = null) {
        $this->__ec = $code ?? __intl_status();
        $this->__em = $fn . '(): ' . $msg;
        __intl_err($this->__ec, $this->__em);
        return false;
    }

    public function format(array $values): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed MessageFormatter'); } return $this->__format('MessageFormatter::format', $values); }
    public function __format($fn, $values) {
        $this->__reset();
        return $this->__doFormat($fn, $values);
    }
    public function __doFormat($fn, $values) {
        if ($this->__kinds === null) {
            // umsg_parse_format: one type per argument across the pattern.
            $kinds = [];
            $list = __msgfmt(1, $this->__h);
            if ($list === false && __intl_status() === 65804) { // U_ARGUMENT_TYPE_MISMATCH
                return $this->__fail($fn, 'Inconsistent types declared for an argument', 65804);
            }
            foreach ($list ?: [] as [$n, $k]) { $kinds[$n] = $k; }
            $this->__kinds = $kinds;
        }
        if (!$this->__tz) { __msgfmt(6, $this->__h, date_default_timezone_get()); $this->__tz = true; }
        $names = []; $vals = [];
        foreach ($values as $key => $v) {
            // umsg_format_helper's key checks.
            if (is_int($key) && ($key < 0 || $key > 2147483647)) {
                return $this->__fail($fn, 'Found negative or too large array key', U_ILLEGAL_ARGUMENT_ERROR);
            }
            $key = (string)$key;
            if (!preg_match('//u', $key)) {
                return $this->__fail($fn, "Invalid UTF-8 data in argument key: '" . $key . "'", U_INVALID_CHAR_FOUND);
            }
            $kind = $this->__kinds[$key] ?? null;
            if ($kind === null) {
                if (is_float($v)) { $c = [1, $v]; }
                elseif (is_int($v) || is_bool($v) || $v === null) { $c = [3, (int)$v]; }
                elseif (is_string($v) || is_object($v)) { $c = [0, (string)$v]; }
                else { return $this->__fail($fn, "No strategy to convert the value given for the argument with key '" . $key . "' is available", U_ILLEGAL_ARGUMENT_ERROR); }
                if ($c[0] === 0 && !preg_match('//u', $c[1])) {
                    return $this->__fail($fn, "Invalid UTF-8 data in string argument: '" . $c[1] . "'", U_INVALID_CHAR_FOUND);
                }
            } elseif ($kind === 0) {
                if (is_array($v)) { __warning_from_caller('Array to string conversion'); $v = 'Array'; }
                $c = [0, (string)$v];
                if (!preg_match('//u', $c[1])) {
                    return $this->__fail($fn, "Invalid UTF-8 data in string argument: '" . $c[1] . "'", U_INVALID_CHAR_FOUND);
                }
            } elseif ($kind === 1) {
                $c = [1, is_float($v) ? $v : (float)$v];
            } elseif ($kind === 2) {
                if (!is_int($v) && !is_float($v)) { $v = (is_string($v) && is_numeric($v)) ? $v + 0 : (int)$v; }
                if ($v > 2147483647 || $v < -2147483648) {
                    return $this->__fail($fn, 'Found PHP ' . (is_int($v) ? 'integer' : 'float') . ' with absolute value too large for 32 bit integer argument', U_ILLEGAL_ARGUMENT_ERROR);
                }
                $c = [2, (int)$v];
            } elseif ($kind === 3) {
                // A named `{x,number,integer}` (msgformat_helpers.cpp kInt64): floats truncate.
                if (is_float($v) && ($v >= 9.2233720368547758E+18 || $v < -9.2233720368547758E+18)) {
                    return $this->__fail($fn, 'Found PHP float with absolute value too large for 64 bit integer argument', U_ILLEGAL_ARGUMENT_ERROR);
                }
                $c = [3, (int)$v];
            } else {
                if (is_int($v) || is_float($v)) { $ms = $v * 1000.0; }
                elseif (is_string($v) && is_numeric($v)) { $ms = ($v + 0) * 1000.0; }
                elseif ($v instanceof DateTimeInterface) { $ms = $v->getTimestamp() * 1000.0 + ((int)$v->format('u')) / 1000; }
                elseif ($v instanceof IntlCalendar) { $ms = $v->getTime(); }
                else { return $this->__fail($fn, "The argument for key '" . $key . "' cannot be used as a date or time", U_ILLEGAL_ARGUMENT_ERROR); }
                $c = [4, $ms];
            }
            $names[] = $key;
            $vals[] = $c;
        }
        $r = __msgfmt(2, $this->__h, $names, $vals);
        return $r === false ? $this->__fail($fn, 'Call to ICU MessageFormat::format() has failed') : $r;
    }
    public static function formatMessage(string $locale, string $pattern, array $values): string|false {
        return self::__formatMessage('MessageFormatter::formatMessage', $locale, $pattern, $values);
    }
    public static function __formatMessage($fn, $locale, $pattern, $values) {
        [$code, $msg] = __intl_err_get();
        $m = self::__create($fn, $locale, $pattern);
        if ($m === null) {
            // msgformat_format.cpp: a syntax error keeps its detailed message
            // and code; other failures only replace the message.
            if (__intl_err_get()[0] === U_PATTERN_SYNTAX_ERROR) { return false; }
            __intl_err($code, $fn . '(): Creating message formatter failed');
            return false;
        }
        __intl_err_raw($code, $msg);
        $r = $m->__doFormat($fn, $values);
        if ($r !== false) { __intl_err(0, null); }
        return $r;
    }
    public function parse(string $string): array|false { if ($this->__h === 0) { throw new Error('Found unconstructed MessageFormatter'); } return $this->__parse('MessageFormatter::parse', $string); }
    public function __parse($fn, $string) {
        $this->__reset();
        $r = __msgfmt(3, $this->__h, $string);
        return $r === false ? $this->__fail($fn, 'Parsing failed') : $r;
    }
    public static function parseMessage(string $locale, string $pattern, string $message): array|false {
        return self::__parseMessage('MessageFormatter::parseMessage', $locale, $pattern, $message);
    }
    public static function __parseMessage($fn, $locale, $pattern, $message) {
        [$code, $msg] = __intl_err_get();
        $m = self::__create($fn, $locale, $pattern);
        // INTL_METHOD_CHECK_STATUS: the creation status with a fixed message.
        if ($m === null) { __intl_err(__intl_err_get()[0], $fn . '(): Creating message formatter failed'); return false; }
        __intl_err_raw($code, $msg);
        $r = __msgfmt(3, $m->__h, $message);
        if ($r === false) { return $m->__fail($fn, 'Parsing failed'); }
        __intl_err(0, null);
        return $r;
    }
    public function setPattern(string $pattern): bool { if ($this->__h === 0) { throw new Error('Found unconstructed MessageFormatter'); } return $this->__setPattern('MessageFormatter::setPattern', $pattern); }
    public function __setPattern($fn, $pattern) {
        $this->__reset();
        $r = __msgfmt(4, $this->__h, $pattern);
        if (is_array($r)) { return $this->__fail($fn, 'Error setting symbol value at line ' . $r[0] . ', offset ' . $r[1]); }
        if ($r === false) { return $this->__fail($fn, 'Error converting pattern to UTF-16'); }
        $this->__pat = $pattern;
        $this->__kinds = null;
        return true;
    }
    public function getPattern(): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed MessageFormatter'); } $this->__reset(); return $this->__pat; }
    public function getLocale(): string { if ($this->__h === 0) { throw new Error('Found unconstructed MessageFormatter'); } $this->__reset(); return __msgfmt(5, $this->__h); }
    public function getErrorCode(): int { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

function msgfmt_create(string $locale, string $pattern): ?MessageFormatter { return MessageFormatter::__create('msgfmt_create', $locale, $pattern); }
function msgfmt_format(MessageFormatter $formatter, array $values): string|false { return $formatter->__format('msgfmt_format', $values); }
function msgfmt_format_message(string $locale, string $pattern, array $values): string|false {
    return MessageFormatter::__formatMessage('msgfmt_format_message', $locale, $pattern, $values);
}
function msgfmt_parse(MessageFormatter $formatter, string $string): array|false { return $formatter->__parse('msgfmt_parse', $string); }
function msgfmt_parse_message(string $locale, string $pattern, string $message): array|false {
    return MessageFormatter::__parseMessage('msgfmt_parse_message', $locale, $pattern, $message);
}
function msgfmt_set_pattern(MessageFormatter $formatter, string $pattern): bool { return $formatter->__setPattern('msgfmt_set_pattern', $pattern); }
function msgfmt_get_pattern(MessageFormatter $formatter): string|false { return $formatter->getPattern(); }
function msgfmt_get_locale(MessageFormatter $formatter): string { return $formatter->getLocale(); }
function msgfmt_get_error_code(MessageFormatter $formatter): int { return $formatter->getErrorCode(); }
function msgfmt_get_error_message(MessageFormatter $formatter): string { return $formatter->getErrorMessage(); }

// Break iterators. setText() runs ICU once over a UTF-8 UText (__brk), so
// offsets are byte offsets like ext/intl's; navigation then follows ICU's
// RuleBasedBreakIterator over the boundary list (following/preceding
// adjust to a code point start, isBoundary leaves the iterator on the
// following boundary) or ext/intl's CodePointBreakIterator (kind 5).
// Kinds: ICU UBreakIteratorType 0..4, 5 code points, 9 rules, 10 binary.
class IntlBreakIterator implements IteratorAggregate {
    const DONE = -1;
    const WORD_NONE = 0; const WORD_NONE_LIMIT = 100; const WORD_NUMBER = 100; const WORD_NUMBER_LIMIT = 200;
    const WORD_LETTER = 200; const WORD_LETTER_LIMIT = 300; const WORD_KANA = 300; const WORD_KANA_LIMIT = 400;
    const WORD_IDEO = 400; const WORD_IDEO_LIMIT = 500;
    const LINE_SOFT = 0; const LINE_SOFT_LIMIT = 100; const LINE_HARD = 100; const LINE_HARD_LIMIT = 200;
    const SENTENCE_TERM = 0; const SENTENCE_TERM_LIMIT = 100; const SENTENCE_SEP = 100; const SENTENCE_SEP_LIMIT = 200;

    protected $__k = 0;
    protected $__src = '';
    protected $__text = null;
    protected $__b = [0];
    protected $__s = [[0]];
    protected $__cp = [];
    protected $__i = 0;
    protected $__last = -1;
    protected $__ec = 0;
    protected $__em = '';

    private function __construct() {}
    public static function __make($kind, $locale) {
        $o = $kind === 5 ? new IntlCodePointBreakIterator() : IntlRuleBasedBreakIterator::__builtin();
        $o->__k = $kind;
        $o->__src = $kind === 5 ? '' : ($locale ?? Locale::__default());
        return $o;
    }
    public static function createCharacterInstance(?string $locale = null): ?IntlBreakIterator { __intl_err(0, ''); return self::__make(0, $locale); }
    public static function createWordInstance(?string $locale = null): ?IntlBreakIterator { __intl_err(0, ''); return self::__make(1, $locale); }
    public static function createLineInstance(?string $locale = null): ?IntlBreakIterator { __intl_err(0, ''); return self::__make(2, $locale); }
    public static function createSentenceInstance(?string $locale = null): ?IntlBreakIterator { __intl_err(0, ''); return self::__make(3, $locale); }
    public static function createTitleInstance(?string $locale = null): ?IntlBreakIterator { __intl_err(0, ''); return self::__make(4, $locale); }
    public static function createCodePointInstance(): IntlCodePointBreakIterator { __intl_err(0, ''); return self::__make(5, null); }

    public function __debugInfo() {
        $v = explode('.', INTL_ICU_VERSION)[0];
        return ['valid' => true, 'text' => $this->__text,
                'type' => $this->__k === 5 ? 'N3PHP22CodePointBreakIteratorE' : 'N6icu_' . $v . '22RuleBasedBreakIteratorE'];
    }
    public function __clone() { $this->__i = 0; $this->__last = -1; }
    public function __reset() { $this->__ec = 0; $this->__em = ''; __intl_err(0, ''); }

    public function setText(string $text): bool {
        $this->__reset();
        $r = __brk(1, $this->__k, $this->__src, $text);
        if ($r === false) { $this->__ec = __intl_status(); $this->__em = 'IntlBreakIterator::setText(): Error setting text'; __intl_err($this->__ec, $this->__em); return false; }
        $this->__text = $text;
        $this->__b = $r[0];
        if ($this->__k === 5) { $this->__cp = $r[1]; $this->__s = null; } else { $this->__s = $r[1]; }
        $this->__i = 0;
        $this->__last = -1;
        return true;
    }
    public function getText(): ?string { $this->__reset(); return $this->__text; }
    public function current(): int { $this->__reset(); return $this->__b[$this->__i]; }
    public function first(): int { $this->__reset(); $this->__i = 0; $this->__last = -1; return 0; }
    public function last(): int { $this->__reset(); $this->__i = count($this->__b) - 1; $this->__last = -1; return $this->__b[$this->__i]; }
    public function __next1() {
        if ($this->__i < count($this->__b) - 1) { $this->__last = $this->__cp[$this->__i] ?? -1; return $this->__b[++$this->__i]; }
        $this->__last = -1;
        return self::DONE;
    }
    public function __prev1() {
        if ($this->__i > 0) { $this->__i--; $this->__last = $this->__cp[$this->__i] ?? -1; return $this->__b[$this->__i]; }
        $this->__last = -1;
        return self::DONE;
    }
    public function next(?int $offset = null): int {
        $this->__reset();
        if ($offset === null) { return $this->__next1(); }
        if ($this instanceof IntlCodePointBreakIterator) {
            // CodePointBreakIterator::next(n): utext_moveIndex32, then the code
            // point AT the new index; a move past either end parks there, DONE.
            $j = $this->__i + $offset; $max = count($this->__b) - 1;
            if ($j < 0 || $j > $max) { $this->__i = $j < 0 ? 0 : $max; $this->__last = -1; return self::DONE; }
            $this->__i = $j; $this->__last = $this->__cp[$j] ?? -1;
            return $this->__b[$j];
        }
        $r = $this->__b[$this->__i];
        for (; $offset > 0; $offset--) { $r = $this->__next1(); }
        for (; $offset < 0; $offset++) { $r = $this->__prev1(); }
        return $r;
    }
    public function previous(): int { $this->__reset(); return $this->__prev1(); }
    // utext_setNativeIndex on UTF-8: back to the start of the code point.
    public function __adjust($off) {
        $t = (string)$this->__text;
        $n = strlen($t);
        if ($off >= $n) { return $n; }
        for ($k = 0; $k < 3 && $off > 0 && (ord($t[$off]) & 0xC0) === 0x80; $k++) { $off--; }
        return $off;
    }
    public function __index($pos) { $j = array_search($pos, $this->__b, true); return $j === false ? -1 : $j; }
    public function following(int $offset): int {
        $this->__reset();
        $n = strlen((string)$this->__text);
        if ($this->__k !== 5) {
            if ($offset >= $n) { $this->__i = count($this->__b) - 1; return self::DONE; }
            if ($offset < 0) { $this->__i = 0; return 0; }
        } elseif ($offset >= $n) { $this->__i = count($this->__b) - 1; $this->__last = -1; return self::DONE; }
        $a = $this->__adjust(max(0, $offset));
        foreach ($this->__b as $j => $p) {
            if ($p > $a) { $this->__i = $j; $this->__last = $this->__cp[$j - 1] ?? -1; return $p; }
        }
        $this->__i = count($this->__b) - 1;
        return self::DONE;
    }
    public function preceding(int $offset): int {
        $this->__reset();
        $n = strlen((string)$this->__text);
        if ($offset > $n) {
            if ($this->__k !== 5) { $this->__i = count($this->__b) - 1; return $this->__b[$this->__i]; }
            $offset = $n;
        }
        $a = $this->__adjust(max(0, $offset));
        for ($j = count($this->__b) - 1; $j >= 0; $j--) {
            if ($this->__b[$j] < $a) { $this->__i = $j; $this->__last = $this->__cp[$j] ?? -1; return $this->__b[$j]; }
        }
        $this->__i = 0;
        $this->__last = -1;
        return self::DONE;
    }
    public function isBoundary(int $offset): bool {
        $this->__reset();
        $n = strlen((string)$this->__text);
        if ($this->__k === 5) {
            $a = $this->__adjust(min(max(0, $offset), $n));
            $this->__i = max(0, $this->__index($a));
            return $a === $offset;
        }
        if ($offset < 0) { $this->__i = 0; return false; }
        if ($offset > $n) { $this->__i = count($this->__b) - 1; return false; }
        $a = $this->__adjust($offset);
        $j = $this->__index($a);
        if ($j >= 0 && $a === $offset) { $this->__i = $j; return true; }
        foreach ($this->__b as $k => $p) {
            if ($p > $a) { $this->__i = $k; return false; }
        }
        $this->__i = count($this->__b) - 1;
        return false;
    }
    public function getLocale(int $type): string|false {
        $this->__reset();
        if ($this->__k === 5) { return ''; }
        // ext/intl reads Locale::getName(): the root locale is '', not 'root'.
        $r = __brk(4, $this->__k, $this->__src, $type);
        return ($r === false || $r === 'root') ? '' : $r;
    }
    public function getIterator(): Iterator { return InternalIterator::__make($this); }
    public function getPartsIterator(int $type = IntlPartsIterator::KEY_SEQUENTIAL): IntlPartsIterator {
        $this->__reset();
        if ($type < 0 || $type > 2) {
            throw new ValueError('IntlBreakIterator::getPartsIterator(): Argument #1 ($type) must be one of IntlPartsIterator::KEY_SEQUENTIAL, IntlPartsIterator::KEY_LEFT, or IntlPartsIterator::KEY_RIGHT');
        }
        return IntlPartsIterator::__make($this, $type);
    }
    public function getErrorCode(): int { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

class IntlRuleBasedBreakIterator extends IntlBreakIterator {
    private static $__mk = false;

    public static function __builtin() { self::$__mk = true; return new IntlRuleBasedBreakIterator(''); }
    public function __construct(string $rules, bool $compiled = false) {
        if (self::$__mk) { self::$__mk = false; return; }
        __intl_err(0, '');
        $fn = 'IntlRuleBasedBreakIterator::__construct';
        if ($this->__k !== 0) { throw new Error('IntlRuleBasedBreakIterator object is already constructed'); }
        $this->__k = $compiled ? 10 : 9;
        $this->__src = $rules;
        if (__brk(0, $this->__k, $rules) === false) {
            $st = __intl_status();
            if ($compiled) { $msg = 'unable to create instance from compiled rules'; }
            elseif ($st === U_INVALID_CHAR_FOUND) { $msg = 'rules were not a valid UTF-8 string'; }
            else { $msg = 'unable to create RuleBasedBreakIterator from rules (parse error on line ' . __intl_str() . ', offset ' . __intl_pos() . ')'; }
            __intl_err($st, $fn . '(): ' . $msg);
            throw new IntlException($fn . '(): ' . $msg);
        }
    }
    public function getRules(): string|false {
        $this->__reset();
        $r = __brk(2, $this->__k, $this->__src);
        return $r === false ? false : $r;
    }
    public function getBinaryRules(): string|false {
        $this->__reset();
        $r = __brk(3, $this->__k, $this->__src);
        return $r === false ? false : $r;
    }
    public function getRuleStatus(): int {
        $this->__reset();
        $v = $this->__s[$this->__i] ?? [0];
        return $v === [] ? 0 : max($v);
    }
    public function getRuleStatusVec(): array|false {
        $this->__reset();
        return $this->__s[$this->__i] ?? [0];
    }
}

class IntlCodePointBreakIterator extends IntlBreakIterator {
    public function getLastCodePoint(): int { $this->__reset(); return $this->__last; }
}

// PHP's generic iterator over an internal object's iteration (here: the
// boundaries of a break iterator, rewound with first()).
final class InternalIterator implements Iterator {
    private $__bi = null;
    private $__k = 0;
    private $__cur = -1;
    private function __construct() {}
    // A ResourceBundle walk: [key, value] of the current index, null at the end.
    private $__rb = null;
    private $__kv = null;
    public static function __make($bi) { $it = new InternalIterator(); $it->__bi = $bi; return $it; }
    public static function __makeRb($rb) { $it = new InternalIterator(); $it->__rb = $rb; return $it; }
    public function current(): mixed { return $this->__rb !== null ? ($this->__kv[1] ?? null) : $this->__cur; }
    public function key(): mixed { return $this->__rb !== null ? ($this->__kv[0] ?? null) : $this->__k; }
    public function next(): void {
        $this->__k++;
        if ($this->__rb !== null) { $this->__kv = $this->__rb->__iterAt($this->__k); return; }
        $this->__cur = $this->__bi->next();
    }
    public function valid(): bool { return $this->__rb !== null ? $this->__kv !== null : $this->__cur !== IntlBreakIterator::DONE; }
    public function rewind(): void {
        $this->__k = 0;
        if ($this->__rb !== null) { $this->__kv = $this->__rb->__iterAt(0); return; }
        $this->__cur = $this->__bi->first();
    }
}

class IntlIterator implements Iterator {
    protected $__list = null;
    protected $__bi = null;
    protected $__mode = 0;
    protected $__k = 0;
    protected $__l = 0;
    protected $__r = -1;
    // A plain list (IntlTimeZone enumerations) or a break iterator's parts.
    public static function __list($items) { $it = new IntlIterator(); $it->__list = $items; return $it; }
    public function current(): mixed {
        if ($this->__list !== null) { return $this->__list[$this->__k] ?? null; }
        return substr((string)$this->__bi->getText(), $this->__l, $this->__r - $this->__l);
    }
    public function key(): mixed {
        if ($this->__list !== null) { return $this->__k; }
        return $this->__mode === 1 ? $this->__l : ($this->__mode === 2 ? $this->__r : $this->__k);
    }
    public function next(): void {
        if ($this->__list !== null) { $this->__k++; return; }
        $this->__l = $this->__r; $this->__r = $this->__bi->next(); $this->__k++;
    }
    public function valid(): bool {
        if ($this->__list !== null) { return $this->__k < count($this->__list); }
        return $this->__r !== IntlBreakIterator::DONE;
    }
    public function rewind(): void {
        $this->__k = 0;
        if ($this->__list === null) { $this->__l = $this->__bi->first(); $this->__r = $this->__bi->next(); }
    }
}

class IntlPartsIterator extends IntlIterator {
    const KEY_SEQUENTIAL = 0; const KEY_LEFT = 1; const KEY_RIGHT = 2;
    public static function __make($bi, $mode) { $it = new IntlPartsIterator(); $it->__bi = $bi; $it->__mode = $mode; return $it; }
    public function getBreakIterator(): IntlBreakIterator { return $this->__bi; }
    public function getRuleStatus(): int { return $this->__bi->getRuleStatus(); }
}

// IntlTimeZone: ICU's TimeZone is rebuilt from the ID on each call (C++ shim
// behind __tz), so the object holds only its ID — which is also what PHP's
// == compares (same ID, same rules).
class IntlTimeZone {
    const DISPLAY_SHORT = 1; const DISPLAY_LONG = 2; const DISPLAY_SHORT_GENERIC = 3; const DISPLAY_LONG_GENERIC = 4;
    const DISPLAY_SHORT_GMT = 5; const DISPLAY_LONG_GMT = 6; const DISPLAY_SHORT_COMMONLY_USED = 7;
    const DISPLAY_GENERIC_LOCATION = 8;
    const TYPE_ANY = 0; const TYPE_CANONICAL = 1; const TYPE_CANONICAL_LOCATION = 2;

    private $__id = '';
    private $__ec = 0;
    private $__em = '';

    private function __construct() {}
    public static function __wrap($id) { $z = new IntlTimeZone(); $z->__id = __tz(0, $id, 0, false)[0]; return $z; }
    public function __clone() { if ($this->__id === '') { throw new Error('Cannot clone uninitialized IntlTimeZone'); } }
    public function __debugInfo() {
        if ($this->__id === '') { return ['valid' => false]; }
        $i = __tz(0, $this->__id, microtime(true) * 1000, false);
        return ['valid' => true, 'id' => $this->__id, 'rawOffset' => $i[1], 'currentOffset' => $i[4] + $i[5]];
    }
    public function __tzid() { return $this->__id; }
    public function __reset() { $this->__ec = 0; $this->__em = ''; __intl_err(0, ''); }
    public function __fail($fn, $msg, $code) {
        $this->__ec = $code; $this->__em = $fn . '(): ' . $msg;
        __intl_err($code, $this->__em);
        return false;
    }
    public static function __err($fn, $msg, $code = U_ILLEGAL_ARGUMENT_ERROR) {
        __intl_err($code, $fn . '(): ' . $msg);
        return false;
    }

    public static function createTimeZone(string $timezoneId): ?IntlTimeZone { return self::__create('IntlTimeZone::createTimeZone', $timezoneId); }
    public static function __create($fn, $id) {
        __intl_err(0, '');
        if (!mb_check_encoding($id, 'UTF-8')) { self::__err($fn, 'could not convert time zone id to UTF-16', U_INVALID_CHAR_FOUND); return null; }
        return self::__wrap($id);
    }
    public static function createDefault(): IntlTimeZone { __intl_err(0, ''); return self::__wrap(__tz(5, '')); }
    public static function getGMT(): IntlTimeZone { __intl_err(0, ''); return self::__wrap('GMT'); }
    public static function getUnknown(): IntlTimeZone { __intl_err(0, ''); return self::__wrap('Etc/Unknown'); }
    public static function fromDateTimeZone(DateTimeZone $timezone): ?IntlTimeZone { return self::__fromDTZ('IntlTimeZone::fromDateTimeZone', $timezone); }
    public static function __fromDTZ($fn, $dtz) {
        __intl_err(0, '');
        [$id, $m] = self::__dtzId($dtz);
        if ($m !== null) { self::__err($fn, $m); return null; }
        return self::__wrap($id);
    }
    // timezone_convert_datetimezone: [ICU id, null] or [null, error message].
    public static function __dtzId($dtz) {
        $n = $dtz->getName();
        if ($n !== '' && ($n[0] === '+' || $n[0] === '-')) {
            $mins = ((int)substr($n, 1, 2) * 60 + (int)substr($n, 4, 2)) * ($n[0] === '-' ? -1 : 1);
            if ($mins <= -1440 || $mins >= 1440) { return [null, "object has an time zone offset that's too large"]; }
            $h = intdiv($mins, 60);
            return [sprintf('GMT%+03d:%02d', $h, abs($mins - $h * 60)), null];
        }
        if (!__datefmt_tz_ok($n)) { return [null, "time zone id '" . $n . "' extracted from ext/date DateTimeZone not recognized"]; }
        return [$n, null];
    }
    public static function createEnumeration($countryOrRawOffset = null): IntlIterator|false {
        __intl_err(0, '');
        $a = $countryOrRawOffset;
        if (is_array($a) || (is_object($a) && !method_exists($a, '__toString'))) {
            throw new TypeError('IntlTimeZone::createEnumeration(): Argument #1 ($countryOrRawOffset) must be of type string|int|null, ' . get_debug_type($a) . ' given');
        }
        if ($a === null) { $r = __tz(4, 0, null, null, 0); }
        elseif (is_int($a) || is_float($a)) { $r = __tz(4, 2, null, (int)$a, 0); }
        else { $r = __tz(4, 1, (string)$a, null, 0); }
        return $r === false ? self::__err('IntlTimeZone::createEnumeration', 'error obtaining enumeration') : IntlIterator::__list($r);
    }
    public static function createTimeZoneIDEnumeration(int $type, ?string $region = null, ?int $rawOffset = null): IntlIterator|false {
        __intl_err(0, '');
        if ($type < 0 || $type > 2) {
            throw new ValueError('IntlTimeZone::createTimeZoneIDEnumeration(): Argument #1 ($type) must be one of IntlTimeZone::TYPE_ANY, IntlTimeZone::TYPE_CANONICAL, or IntlTimeZone::TYPE_CANONICAL_LOCATION');
        }
        if ($rawOffset !== null && ($rawOffset < -2147483648 || $rawOffset > 2147483647)) {
            throw new ValueError('IntlTimeZone::createTimeZoneIDEnumeration(): Argument #3 ($rawOffset) must be between -2147483648 and 2147483647');
        }
        $r = __tz(4, 3, $region, $rawOffset, $type);
        return $r === false ? self::__err('IntlTimeZone::createTimeZoneIDEnumeration', 'error obtaining enumeration') : IntlIterator::__list($r);
    }
    public static function countEquivalentIDs(string $timezoneId): int|false {
        __intl_err(0, '');
        $r = __tz(3, $timezoneId, 7, 0, null);
        return $r === false ? self::__err('IntlTimeZone::countEquivalentIDs', 'could not convert time zone id to UTF-16', U_INVALID_CHAR_FOUND) : $r[1];
    }
    // op: shim string lookup; $msg on ICU failure.
    public static function __str($fn, $op, $id, $n, $region, $msg) {
        __intl_err(0, '');
        if (!mb_check_encoding($id, 'UTF-8')) { return self::__err($fn, 'could not convert time zone id to UTF-16', U_INVALID_CHAR_FOUND); }
        $r = __tz(3, $id, $op, $n, $region);
        if ($r === false) { return self::__err($fn, $msg, __intl_status()); }
        return $r;
    }
    public static function getEquivalentID(string $timezoneId, int $offset): string|false {
        $r = self::__str('IntlTimeZone::getEquivalentID', 0, $timezoneId, $offset, null, 'error obtaining equivalent ID');
        return $r === false ? false : $r[0];
    }
    public static function getCanonicalID(string $timezoneId, &$isSystemId = null): string|false {
        $r = self::__str('IntlTimeZone::getCanonicalID', 1, $timezoneId, 0, null, 'error obtaining canonical ID');
        if ($r === false) { return false; }
        if (func_num_args() > 1) { $isSystemId = $r[1] === 1; }
        return $r[0];
    }
    public static function getRegion(string $timezoneId): string|false {
        $r = self::__str('IntlTimeZone::getRegion', 2, $timezoneId, 0, null, 'error obtaining region');
        if ($r === false) { return false; }
        // ext/intl's char[3] buffer: a 3-letter region leaves ICU's warning.
        if (strlen($r[0]) === 3) { __intl_err(-124, ''); }
        return $r[0];
    }
    public static function getIanaID(string $timezoneId): string|false {
        $r = self::__str('IntlTimeZone::getIanaID', 3, $timezoneId, 0, null, 'error obtaining IANA ID');
        return ($r === false || $r[0] === '') ? ($r === false ? false : self::__err('IntlTimeZone::getIanaID', 'error obtaining IANA ID')) : $r[0];
    }
    public static function getWindowsID(string $timezoneId): string|false {
        $r = self::__str('IntlTimeZone::getWindowsID', 4, $timezoneId, 0, null, 'unable to get windows timezone');
        if ($r === false) { return false; }
        return $r[0] === '' ? self::__err('IntlTimeZone::getWindowsID', 'unknown system timezone') : $r[0];
    }
    public static function getIDForWindowsID(string $timezoneId, ?string $region = null): string|false {
        $r = self::__str('IntlTimeZone::getIDForWindowsID', 5, $timezoneId, 0, $region, 'unable to get windows timezone');
        if ($r === false) { return false; }
        return $r[0] === '' ? self::__err('IntlTimeZone::getIDForWindowsID', 'unknown windows timezone') : $r[0];
    }
    public static function getTZDataVersion(): string|false {
        __intl_err(0, '');
        $r = __tz(3, '', 6, 0, null);
        return $r === false ? false : $r[0];
    }

    public function getID(): string|false { if ($this->__id === '') { throw new Error('Found unconstructed IntlTimeZone'); } $this->__reset(); return $this->__id; }
    public function getRawOffset(): int { if ($this->__id === '') { throw new Error('Found unconstructed IntlTimeZone'); } $this->__reset(); return __tz(0, $this->__id, 0, false)[1]; }
    public function getDSTSavings(): int { if ($this->__id === '') { throw new Error('Found unconstructed IntlTimeZone'); } $this->__reset(); return __tz(0, $this->__id, 0, false)[2]; }
    public function useDaylightTime(): bool { if ($this->__id === '') { throw new Error('Found unconstructed IntlTimeZone'); } $this->__reset(); return __tz(0, $this->__id, 0, false)[3] === 1; }
    public function getOffset(float $timestamp, bool $local, &$rawOffset, &$dstOffset): bool { if ($this->__id === '') { throw new Error('Found unconstructed IntlTimeZone'); }
        $this->__reset();
        $i = __tz(0, $this->__id, $timestamp, $local);
        if ($i[6] === 1) { return $this->__fail('IntlTimeZone::getOffset', 'error obtaining offset', U_ILLEGAL_ARGUMENT_ERROR); }
        $rawOffset = $i[4];
        $dstOffset = $i[5];
        return true;
    }
    public function hasSameRules(IntlTimeZone $other): bool { if ($this->__id === '') { throw new Error('Found unconstructed IntlTimeZone'); } $this->__reset(); return __tz(2, $this->__id, $other->__id); }
    public function getDisplayName(bool $dst = false, int $style = self::DISPLAY_LONG, ?string $locale = null): string|false { if ($this->__id === '') { throw new Error('Found unconstructed IntlTimeZone'); }
        $this->__reset();
        if ($style < 1 || $style > 8) { return $this->__fail('IntlTimeZone::getDisplayName', 'wrong display type', U_ILLEGAL_ARGUMENT_ERROR); }
        $r = __tz(1, $this->__id, $dst, $style, ($locale === null || $locale === '') ? Locale::__default() : $locale);
        return $r === false ? $this->__fail('IntlTimeZone::getDisplayName', 'error obtaining display name', __intl_status()) : $r;
    }
    public function toDateTimeZone(): DateTimeZone|false { if ($this->__id === '') { throw new Error('Found unconstructed IntlTimeZone'); }
        $this->__reset();
        $id = $this->__id;
        if (strncmp($id, 'GMT+', 4) === 0 || strncmp($id, 'GMT-', 4) === 0) { $id = substr($id, 3); }
        try {
            return new DateTimeZone($id);
        } catch (Exception $e) {
            throw new IntlException('DateTimeZone constructor threw exception', 0, $e);
        }
    }
    public function getErrorCode(): int|false { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string|false {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

function intltz_create_time_zone(string $timezoneId): ?IntlTimeZone { return IntlTimeZone::__create('intltz_create_time_zone', $timezoneId); }
function intltz_create_default(): IntlTimeZone { return IntlTimeZone::createDefault(); }
function intltz_get_gmt(): IntlTimeZone { return IntlTimeZone::getGMT(); }
function intltz_get_unknown(): IntlTimeZone { return IntlTimeZone::getUnknown(); }
function intltz_from_date_time_zone(DateTimeZone $timezone): ?IntlTimeZone { return IntlTimeZone::__fromDTZ('intltz_from_date_time_zone', $timezone); }
function intltz_create_enumeration($countryOrRawOffset = null): IntlIterator|false { return IntlTimeZone::createEnumeration($countryOrRawOffset); }
function intltz_create_time_zone_id_enumeration(int $type, ?string $region = null, ?int $rawOffset = null): IntlIterator|false {
    return IntlTimeZone::createTimeZoneIDEnumeration($type, $region, $rawOffset);
}
function intltz_count_equivalent_ids(string $timezoneId): int|false { return IntlTimeZone::countEquivalentIDs($timezoneId); }
function intltz_get_equivalent_id(string $timezoneId, int $offset): string|false { return IntlTimeZone::getEquivalentID($timezoneId, $offset); }
function intltz_get_canonical_id(string $timezoneId, &$isSystemId = null): string|false {
    $r = IntlTimeZone::getCanonicalID($timezoneId, $s);
    if (func_num_args() > 1 && $r !== false) { $isSystemId = $s; }
    return $r;
}
function intltz_get_region(string $timezoneId): string|false { return IntlTimeZone::getRegion($timezoneId); }
function intltz_get_iana_id(string $timezoneId): string|false { return IntlTimeZone::getIanaID($timezoneId); }
function intltz_get_windows_id(string $timezoneId): string|false { return IntlTimeZone::getWindowsID($timezoneId); }
function intltz_get_id_for_windows_id(string $timezoneId, ?string $region = null): string|false { return IntlTimeZone::getIDForWindowsID($timezoneId, $region); }
function intltz_get_tz_data_version(): string|false { return IntlTimeZone::getTZDataVersion(); }
function intltz_get_id(IntlTimeZone $timezone): string|false { return $timezone->getID(); }
function intltz_get_raw_offset(IntlTimeZone $timezone): int { return $timezone->getRawOffset(); }
function intltz_get_dst_savings(IntlTimeZone $timezone): int { return $timezone->getDSTSavings(); }
function intltz_use_daylight_time(IntlTimeZone $timezone): bool { return $timezone->useDaylightTime(); }
function intltz_get_offset(IntlTimeZone $timezone, float $timestamp, bool $local, &$rawOffset, &$dstOffset): bool {
    return $timezone->getOffset($timestamp, $local, $rawOffset, $dstOffset);
}
function intltz_has_same_rules(IntlTimeZone $timezone, IntlTimeZone $other): bool { return $timezone->hasSameRules($other); }
function intltz_get_display_name(IntlTimeZone $timezone, bool $dst = false, int $style = IntlTimeZone::DISPLAY_LONG, ?string $locale = null): string|false {
    return $timezone->getDisplayName($dst, $style, $locale);
}
function intltz_to_date_time_zone(IntlTimeZone $timezone): DateTimeZone|false { return $timezone->toDateTimeZone(); }
function intltz_get_error_code(IntlTimeZone $timezone): int|false { return $timezone->getErrorCode(); }
function intltz_get_error_message(IntlTimeZone $timezone): string|false { return $timezone->getErrorMessage(); }

class IntlCalendar {
    const FIELD_ERA = 0; const FIELD_YEAR = 1; const FIELD_MONTH = 2; const FIELD_WEEK_OF_YEAR = 3;
    const FIELD_WEEK_OF_MONTH = 4; const FIELD_DATE = 5; const FIELD_DAY_OF_YEAR = 6; const FIELD_DAY_OF_WEEK = 7;
    const FIELD_DAY_OF_WEEK_IN_MONTH = 8; const FIELD_AM_PM = 9; const FIELD_HOUR = 10; const FIELD_HOUR_OF_DAY = 11;
    const FIELD_MINUTE = 12; const FIELD_SECOND = 13; const FIELD_MILLISECOND = 14; const FIELD_ZONE_OFFSET = 15;
    const FIELD_DST_OFFSET = 16; const FIELD_YEAR_WOY = 17; const FIELD_DOW_LOCAL = 18; const FIELD_EXTENDED_YEAR = 19;
    const FIELD_JULIAN_DAY = 20; const FIELD_MILLISECONDS_IN_DAY = 21; const FIELD_IS_LEAP_MONTH = 22;
    const FIELD_FIELD_COUNT = 24; const FIELD_DAY_OF_MONTH = 5;
    const DOW_SUNDAY = 1; const DOW_MONDAY = 2; const DOW_TUESDAY = 3; const DOW_WEDNESDAY = 4;
    const DOW_THURSDAY = 5; const DOW_FRIDAY = 6; const DOW_SATURDAY = 7;
    const DOW_TYPE_WEEKDAY = 0; const DOW_TYPE_WEEKEND = 1; const DOW_TYPE_WEEKEND_OFFSET = 2; const DOW_TYPE_WEEKEND_CEASE = 3;
    const WALLTIME_FIRST = 1; const WALLTIME_LAST = 0; const WALLTIME_NEXT_VALID = 2;

    protected $__h = 0;
    protected $__ec = 0;
    protected $__em = '';
    // A handle IntlGregorianCalendar's constructor adopts instead of opening one.
    protected static $__adopt = 0;

    private function __construct() {}
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    public function __hid() { return $this->__h; }
    public function __clone() { if ($this->__h === 0) { throw new Error('Cannot clone uninitialized IntlCalendar'); }
        $h = __intl_clone($this->__h);
        $this->__h = $h;
        if ($h === 0) { throw new Error('Cannot clone object of class ' . get_class($this)); }
    }
    // Wraps an open handle in the class PHP picks: Gregorian calendars
    // (exactly, not iso8601) become IntlGregorianCalendar.
    public static function __wrap($h) {
        if (__cal(8, $h) === 'gregorian') {
            IntlCalendar::$__adopt = $h;
            return new IntlGregorianCalendar();
        }
        $c = new IntlCalendar();
        $c->__h = $h;
        return $c;
    }
    public static function __open($fn, $tz, $locale) {
        $h = __cal(0, 0, $tz, $locale);
        if ($h === 0) {
            $m = $fn . '(): Error creating ICU Calendar object';
            __intl_err(__intl_status(), $m);
            return null;
        }
        return $h;
    }
    public function __debugInfo() {
        if ($this->__h === 0) { return ['valid' => false]; }
        $tz = $this->getTimeZone();
        $r = ['valid' => true, 'type' => __cal(8, $this->__h), 'timeZone' => $tz->__debugInfo(),
              'locale' => __cal(9, $this->__h, 1)];
        $names = ['era', 'year', 'month', 'week of year', 'week of month', 'day of year', 'day of month',
                  'day of week', 'day of week in month', 'AM/PM', 'hour', 'hour of day', 'minute', 'second',
                  'millisecond', 'zone offset', 'DST offset', 'year for week of year', 'localized day of week',
                  'extended year', 'julian day', 'milliseconds in day', 'is leap month'];
        $f = [];
        foreach ($names as $i => $n) {
            $v = __cal(1, $this->__h, 0, $i < 5 ? $i : ($i === 5 ? 6 : ($i === 6 ? 5 : $i)), 0, 0);
            $f[$n] = $v;
        }
        $r['fields'] = $f;
        __intl_err(0, '');
        return $r;
    }
    public function __reset() { $this->__ec = 0; $this->__em = ''; __intl_err(0, ''); }
    public function __fail($fn, $msg, $code = null) {
        $this->__ec = $code ?? __intl_status();
        $this->__em = $fn . '(): ' . $msg;
        __intl_err($this->__ec, $this->__em);
        return false;
    }
    // Procedural intlcal_* functions shift the argument numbers by one.
    public static function __n($fn, $n) { return strpos($fn, '::') === false ? $n + 1 : $n; }
    public static function __field($fn, $f, $n = 1) {
        if ($f < 0 || $f >= self::FIELD_FIELD_COUNT) {
            throw new ValueError($fn . '(): Argument #' . self::__n($fn, $n) . ' ($field) must be a valid field');
        }
    }
    public static function __dow($fn, $d) {
        if ($d < 1 || $d > 7) {
            throw new ValueError($fn . '(): Argument #' . self::__n($fn, 1) . ' ($dayOfWeek) must be a valid day of the week');
        }
    }
    public function __op($fn, $op, $f, $v = 0, $ms = 0.0) {
        $this->__reset();
        $r = __cal(1, $this->__h, $op, $f, $v, $ms);
        return $r === false ? $this->__fail($fn, 'Call to ICU method has failed') : $r;
    }

    public static function createInstance($timezone = null, ?string $locale = null): ?IntlCalendar {
        return self::__create('IntlCalendar::createInstance', $timezone, $locale);
    }
    public static function __create($fn, $timezone, $locale) {
        __intl_err(0, '');
        IntlDateFormatter::__zppTz($fn, $timezone, 1, 'timezone');
        $tz = IntlDateFormatter::__tz($fn, $timezone);
        if ($tz === false) { __intl_err(U_ILLEGAL_ARGUMENT_ERROR, __intl_err_get()[1]); return null; }
        $h = self::__open($fn, $tz, $locale ?? Locale::__default());
        return $h === null ? null : self::__wrap($h);
    }
    public static function fromDateTime(DateTime|string $datetime, ?string $locale = null): ?IntlCalendar {
        return self::__fromDateTime('IntlCalendar::fromDateTime', $datetime, $locale);
    }
    public static function __fromDateTime($fn, $datetime, $locale) {
        __intl_err(0, '');
        if (!($datetime instanceof DateTime)) { $datetime = new DateTime((string)$datetime); }
        $ms = $datetime->getTimestamp() * 1000.0;
        $tz = $datetime->getTimezone();
        $c = self::__create($fn, $tz === false ? null : $tz, $locale);
        if ($c !== null) { __cal(3, $c->__h, $ms); }
        return $c;
    }
    public static function getAvailableLocales(): array { return __cal(15, 0); }
    public static function getKeywordValuesForLocale(string $keyword, string $locale, bool $onlyCommon): IntlIterator|false {
        __intl_err(0, '');
        $r = __cal(16, 0, $keyword, $locale, $onlyCommon);
        if ($r === false) {
            __intl_err(__intl_status(), 'IntlCalendar::getKeywordValuesForLocale(): error calling underlying method');
            return false;
        }
        return IntlIterator::__list($r);
    }
    public static function getNow(): float { return __cal(14, 0); }

    public function getTime(): float|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__getTime('IntlCalendar::getTime'); }
    public function __getTime($fn) {
        $this->__reset();
        $r = __cal(2, $this->__h);
        return $r === false ? $this->__fail($fn, 'error calling ICU Calendar::getTime') : $r;
    }
    public function setTime(float $timestamp): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__setTime('IntlCalendar::setTime', $timestamp); }
    public function __setTime($fn, $ms) {
        $this->__reset();
        return __cal(3, $this->__h, $ms) === false ? $this->__fail($fn, 'Call to ICU method has failed') : true;
    }
    public function get(int $field): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__get('IntlCalendar::get', $field); }
    public function __get($fn, $field) { self::__field($fn, $field); return $this->__op($fn, 0, $field); }
    public function add(int $field, int $value): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__add('IntlCalendar::add', $field, $value); }
    public function __add($fn, $field, $value) {
        self::__field($fn, $field);
        return $this->__op($fn, 2, $field, $value) !== false;
    }
    public function roll(int $field, $value): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__roll('IntlCalendar::roll', $field, $value); }
    public function __roll($fn, $field, $value) {
        self::__field($fn, $field);
        if (is_bool($value)) {
            __deprecated_from_caller($fn . '(): Passing bool is deprecated, use 1 or -1 instead');
            $value = $value ? 1 : -1;
        }
        return $this->__op($fn, 3, $field, (int)$value) !== false;
    }
    public function clear(?int $field = null): true { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__clear('IntlCalendar::clear', $field); }
    public function __clear($fn, $field) {
        if ($field !== null) { self::__field($fn, $field); }
        $this->__op($fn, 4, $field ?? -1);
        return true;
    }
    public function isSet(int $field): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__isSet('IntlCalendar::isSet', $field); }
    public function __isSet($fn, $field) { self::__field($fn, $field); return $this->__op($fn, 5, $field) === 1; }
    public function getMinimum(int $field): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__limit('IntlCalendar::getMinimum', 0, $field); }
    public function getMaximum(int $field): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__limit('IntlCalendar::getMaximum', 1, $field); }
    public function getGreatestMinimum(int $field): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__limit('IntlCalendar::getGreatestMinimum', 2, $field); }
    public function getLeastMaximum(int $field): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__limit('IntlCalendar::getLeastMaximum', 3, $field); }
    public function getActualMinimum(int $field): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__limit('IntlCalendar::getActualMinimum', 4, $field); }
    public function getActualMaximum(int $field): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__limit('IntlCalendar::getActualMaximum', 5, $field); }
    public function __limit($fn, $kind, $field) { self::__field($fn, $field); return $this->__op($fn, 6 + $kind, $field); }
    public function fieldDifference(float $timestamp, int $field): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); }
        return $this->__fieldDifference('IntlCalendar::fieldDifference', $timestamp, $field);
    }
    public function __fieldDifference($fn, $ms, $field) { self::__field($fn, $field, 2); return $this->__op($fn, 12, $field, 0, $ms); }
    public function set(int $year, int $month, ?int $dayOfMonth = null, ?int $hour = null, ?int $minute = null, ?int $second = null): true {
        $a = func_get_args();
        if (count($a) > 2) {
            __deprecated_from_caller('Calling IntlCalendar::set() with more than 2 arguments is deprecated, use either IntlCalendar::setDate() or IntlCalendar::setDateTime() instead');
        }
        return $this->__set('IntlCalendar::set', $a);
    }
    // intlcal_set: zpp "Oll|llll", then int32 ranges, then the field / variant.
    public function __set($fn, $a) {
        $n = count($a);
        $proc = strpos($fn, '::') === false;
        if ($n > 6) {
            throw new ArgumentCountError($fn . '() expects at most ' . ($proc ? 7 : 6) . ' arguments, ' . ($proc ? $n + 1 : $n) . ' given');
        }
        $names = ['year', 'month', 'dayOfMonth', 'hour', 'minute', 'second'];
        foreach ($a as $i => $v) {
            // The optional ints are plain `int` in php's arginfo: null is
            // coerced with the usual deprecation (after set()'s own notice).
            if ($v === null && $i >= 2) {
                __deprecated_from_caller($fn . '(): Passing null to parameter #' . self::__n($fn, $i + 1) . ' ($' . $names[$i] . ') of type int is deprecated');
                $a[$i] = $v = 0;
            }
            if ($v !== null) { self::__int32($fn, $v, self::__n($fn, $i + 1), $names[$i]); }
        }
        if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); }
        if ($n === 4) {
            throw new ArgumentCountError('IntlCalendar::set() has no variant with exactly 4 parameters');
        }
        $this->__reset();
        if ($n === 2) {
            if ($a[0] < 0 || $a[0] >= self::FIELD_FIELD_COUNT) {
                throw new ValueError($fn . '(): Argument #' . self::__n($fn, 1) . ' ($year) must be a valid field');
            }
            __cal(1, $this->__h, 1, $a[0], $a[1], 0);
            return true;
        }
        $this->__fields($a);
        return true;
    }
    // Calendar::set(y, m, d[, h, i[, s]]).
    public function __fields($a) {
        foreach ([1, 2, 5, 11, 12, 13] as $i => $f) {
            if (array_key_exists($i, $a) && $a[$i] !== null) { __cal(1, $this->__h, 1, $f, $a[$i], 0); }
        }
    }
    // ZEND_VALUE_ERROR_OUT_OF_BOUND_VALUE.
    public static function __int32($fn, $v, $pos, $name) {
        if ($v < -2147483648 || $v > 2147483647) {
            throw new ValueError($fn . '(): Argument #' . $pos . ' ($' . $name . ') must be between -2147483648 and 2147483647');
        }
    }
    public static function __int32s($fn, $a) {
        foreach (['year', 'month', 'dayOfMonth', 'hour', 'minute', 'second'] as $i => $name) {
            if (isset($a[$i])) { self::__int32($fn, $a[$i], $i + 1, $name); }
        }
    }
    public function setDate(int $year, int $month, int $dayOfMonth): void {
        self::__int32s('IntlCalendar::setDate', [$year, $month, $dayOfMonth]);
        if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } $this->__reset(); $this->__fields([$year, $month, $dayOfMonth]); }
    public function setDateTime(int $year, int $month, int $dayOfMonth, int $hour, int $minute, ?int $second = null): void {
        self::__int32s('IntlCalendar::setDateTime', [$year, $month, $dayOfMonth, $hour, $minute, $second]);
        if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); }
        $this->__reset();
        $this->__fields([$year, $month, $dayOfMonth, $hour, $minute, $second]);
    }
    public function getTimeZone(): IntlTimeZone|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); }
        $this->__reset();
        $id = __cal(10, $this->__h);
        return $id === false ? $this->__fail('IntlCalendar::getTimeZone', 'Call to ICU method has failed') : IntlTimeZone::__wrap($id);
    }
    public function setTimeZone($timezone): bool { IntlDateFormatter::__zppTz('IntlCalendar::setTimeZone', $timezone, 1, 'timezone'); if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__setTimeZone('IntlCalendar::setTimeZone', $timezone); }
    public function __setTimeZone($fn, $timezone) {
        IntlDateFormatter::__zppTz($fn, $timezone, strpos($fn, '::') === false ? 2 : 1, 'timezone');
        $this->__reset();
        if ($timezone === null) { return true; }
        $id = IntlDateFormatter::__tz($fn, $timezone);
        if ($id === false) { return $this->__fail($fn, substr(__intl_err_get()[1], strlen($fn) + 4), U_ILLEGAL_ARGUMENT_ERROR); }
        return __cal(11, $this->__h, $id) === false ? $this->__fail($fn, 'Call to ICU method has failed') : true;
    }
    public function getType(): string { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } $this->__reset(); return __cal(8, $this->__h); }
    public function getLocale(int $type): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__getLocale('IntlCalendar::getLocale', $type); }
    public function __getLocale($fn, $type) {
        if ($type !== 0 && $type !== 1) {
            throw new ValueError($fn . '(): Argument #' . self::__n($fn, 1) . ' ($type) must be either Locale::ACTUAL_LOCALE or Locale::VALID_LOCALE');
        }
        $this->__reset();
        $r = __cal(9, $this->__h, $type);
        return $r === false ? $this->__fail($fn, 'Call to ICU method has failed') : $r;
    }
    public function __attr($a) { $this->__reset(); return __cal(4, $this->__h, $a); }
    public function isLenient(): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__attr(0) !== 0; }
    public function setLenient(bool $lenient): true { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } $this->__reset(); __cal(5, $this->__h, 0, $lenient ? 1 : 0); return true; }
    public function getFirstDayOfWeek(): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__attr(1); }
    public function setFirstDayOfWeek(int $dayOfWeek): true { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__setFirstDayOfWeek('IntlCalendar::setFirstDayOfWeek', $dayOfWeek); }
    public function __setFirstDayOfWeek($fn, $d) { self::__dow($fn, $d); $this->__reset(); __cal(5, $this->__h, 1, $d); return true; }
    public function getMinimalDaysInFirstWeek(): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__attr(2); }
    public function setMinimalDaysInFirstWeek(int $days): true { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__setMinimalDays('IntlCalendar::setMinimalDaysInFirstWeek', $days); }
    public function __setMinimalDays($fn, $d) {
        if ($d < 1 || $d > 7) {
            throw new ValueError($fn . '(): Argument #' . self::__n($fn, 1) . ' ($days) must be between 1 and 7');
        }
        $this->__reset(); __cal(5, $this->__h, 2, $d); return true;
    }
    public function getRepeatedWallTimeOption(): int { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__attr(3); }
    public function getSkippedWallTimeOption(): int { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__attr(4); }
    public function setRepeatedWallTimeOption(int $option): true { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__setWallTime('IntlCalendar::setRepeatedWallTimeOption', 3, $option); }
    public function setSkippedWallTimeOption(int $option): true { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__setWallTime('IntlCalendar::setSkippedWallTimeOption', 4, $option); }
    public function __setWallTime($fn, $a, $o) {
        if ($a === 3 && $o !== 0 && $o !== 1) {
            throw new ValueError($fn . '(): Argument #' . self::__n($fn, 1) . ' ($option) must be either IntlCalendar::WALLTIME_FIRST or IntlCalendar::WALLTIME_LAST');
        }
        if ($a === 4 && ($o < 0 || $o > 2)) {
            throw new ValueError($fn . '(): Argument #' . self::__n($fn, 1) . ' ($option) must be one of IntlCalendar::WALLTIME_FIRST, IntlCalendar::WALLTIME_LAST, or IntlCalendar::WALLTIME_NEXT_VALID');
        }
        $this->__reset(); __cal(5, $this->__h, $a, $o); return true;
    }
    public function __query($fn, $op, $v = 0, $ms = 0.0, $msg = 'Call to ICU method has failed') {
        $this->__reset();
        $r = __cal(6, $this->__h, $op, $v, $ms);
        return $r === false ? $this->__fail($fn, $msg) : $r;
    }
    public function inDaylightTime(): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__query('IntlCalendar::inDaylightTime', 0) === 1; }
    public function isWeekend(?float $timestamp = null): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__isWeekend('IntlCalendar::isWeekend', $timestamp); }
    public function __isWeekend($fn, $ms) {
        if ($ms === null) {
            $ms = __cal(2, $this->__h);
            if ($ms === false) { $this->__fail($fn, 'Error calling ICU method'); return false; }
        }
        return $this->__query($fn, 1, 0, $ms, 'Error calling ICU method') === 1;
    }
    public function getDayOfWeekType(int $dayOfWeek): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__dowQuery('IntlCalendar::getDayOfWeekType', 2, $dayOfWeek); }
    public function getWeekendTransition(int $dayOfWeek): int|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__dowQuery('IntlCalendar::getWeekendTransition', 3, $dayOfWeek); }
    public function __dowQuery($fn, $op, $d) { self::__dow($fn, $d); return $this->__query($fn, $op, $d); }
    public function isEquivalentTo(IntlCalendar $other): bool { return $this->__equiv('IntlCalendar::isEquivalentTo', $other); }
    public function equals(IntlCalendar $other): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__cmp('IntlCalendar::equals', $other, 0); }
    public function before(IntlCalendar $other): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__cmp('IntlCalendar::before', $other, -1); }
    public function after(IntlCalendar $other): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__cmp('IntlCalendar::after', $other, 1); }
    // calendar_methods.cpp: an unconstructed second operand ("Argument #2"
    // has no name in the method form, `$other` in the intlcal_* one).
    public static function __uninit($fn, $other) {
        if ($other->__h === 0) { throw new Error($fn . '(): Argument #2' . (strpos($fn, '::') === false ? ' ($other)' : '') . ' is uninitialized'); }
    }
    public function __equiv($fn, $other) {
        if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); }
        self::__uninit($fn, $other);
        $this->__reset();
        return __cal(7, $this->__h, $other->__h);
    }
    public function __cmp($fn, $other, $want) {
        if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); }
        self::__uninit($fn, $other);
        $this->__reset();
        $a = __cal(2, $this->__h);
        $b = $a === false ? false : __cal(2, $other->__h);
        if ($b === false) { $this->__fail($fn, 'Call to ICU method has failed'); return false; }
        // ICU Calendar::equals compares the instant only (not the calendar type).
        if ($want === 0) { return $a == $b; }
        return $want < 0 ? $a < $b : $a > $b;
    }
    public function toDateTime(): DateTime|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__toDateTime('IntlCalendar::toDateTime'); }
    public function __toDateTime($fn) {
        $this->__reset();
        $ms = __cal(2, $this->__h);
        if ($ms === false) { return $this->__fail($fn, 'error calling ICU Calendar::getTime'); }
        $tz = $this->getTimeZone()->toDateTimeZone();
        if ($tz === false) { return $this->__fail($fn, 'Unable to convert IntlTimeZone to DateTimeZone', U_ILLEGAL_ARGUMENT_ERROR); }
        $d = new DateTime('@' . (int)($ms / 1000));
        $d->setTimezone($tz);
        return $d;
    }
    public function getErrorCode(): int|false { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string|false {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

class IntlGregorianCalendar extends IntlCalendar {
    private static $__fnName = null;
    public function __construct($timezoneOrYear = null, $localeOrMonth = null, $day = null, $hour = null, $minute = null, $second = null) {
        if (IntlCalendar::$__adopt !== 0) {
            $this->__h = IntlCalendar::$__adopt;
            IntlCalendar::$__adopt = 0;
            return;
        }
        $fn = self::$__fnName ?? 'IntlGregorianCalendar::__construct';
        self::$__fnName = null;
        __intl_err_raw(0, ''); // the constructor body resets before its argument checks
        $a = func_get_args();
        if (count($a) > 2 && $fn === 'IntlGregorianCalendar::__construct') {
            __deprecated_from_caller('Calling IntlGregorianCalendar::__construct() with more than 2 arguments is deprecated, use either IntlGregorianCalendar::createFromDate() or IntlGregorianCalendar::createFromDateTime() instead');
        }
        // _php_intlgregcal_constructor_body: count, variant, zpp, then state.
        if (count($a) > 6) { throw new ArgumentCountError('Too many arguments'); }
        $all = $a;
        while ($a !== [] && end($a) === null) { array_pop($a); }
        $n = count($a);
        if ($n === 4) { throw new ArgumentCountError('No variant with 4 arguments (excluding trailing NULLs)'); }
        $names = ['timezoneOrYear', 'localeOrMonth', 'day', 'hour', 'minute', 'second'];
        if ($n > 2) {
            foreach ($all as $i => $v) { $a[$i] = self::__long($fn, $v, $i + 1, $names[$i]); }
            $a = array_slice($a, 0, $n);
        } else {
            IntlDateFormatter::__zppTz($fn, $a[0] ?? null, 1, 'timezoneOrYear');
        }
        if ($this->__h !== 0) { throw new Error('IntlGregorianCalendar object is already constructed'); }
        __intl_err(0, '');
        if ($n <= 2) {
            $tz = IntlDateFormatter::__tz($fn, $a[0] ?? null);
            if ($tz === false) { throw new IntlException(__intl_err_get()[1]); }
            $h = IntlCalendar::__open($fn, $tz, isset($a[1]) ? (string)$a[1] : Locale::__default());
        } else {
            foreach ($a as $i => $v) { IntlCalendar::__int32($fn, $v, $i + 1, $names[$i]); }
            $h = self::__dated($fn, $a);
        }
        if ($h === null) { throw new IntlException(__intl_err_get()[1]); }
        $this->__h = $h;
    }
    // zpp "l" for the untyped constructor arguments.
    public static function __long($fn, $v, $pos, $name) {
        if (is_int($v)) { return $v; }
        if (is_bool($v)) { return (int)$v; }
        if ($v === null) {
            __deprecated_from_caller($fn . '(): Passing null to parameter #' . $pos . ' ($' . $name . ') of type int is deprecated');
            return 0;
        }
        if (is_string($v) && is_numeric($v)) { $v = $v + 0; if (is_int($v)) { return $v; } }
        if (is_float($v) && is_finite($v) && $v >= -9.2233720368547758E+18 && $v < 9.2233720368547758E+18) {
            if ($v != floor($v)) {
                __deprecated_from_caller('Implicit conversion from float ' . var_export($v, true) . ' to int loses precision');
            }
            return (int)$v;
        }
        throw new TypeError($fn . '(): Argument #' . $pos . ' ($' . $name . ') must be of type int, ' . get_debug_type($v) . ' given');
    }
    // GregorianCalendar(y, m, d[, h, i[, s]]): ICU's default locale, PHP's default zone.
    public static function __dated($fn, $a) {
        $h = IntlCalendar::__open($fn, date_default_timezone_get(), __intl_locale_default());
        if ($h !== null) {
            __cal(1, $h, 4, -1, 0, 0);
            foreach ([1, 2, 5, 11, 12, 13] as $i => $f) {
                if (array_key_exists($i, $a) && $a[$i] !== null) { __cal(1, $h, 1, $f, (int)$a[$i], 0); }
            }
        }
        return $h;
    }
    public static function __procedural(array $a) {
        self::$__fnName = 'intlgregcal_create_instance';
        return new IntlGregorianCalendar(...$a);
    }
    public static function createFromDate(int $year, int $month, int $dayOfMonth): static {
        __intl_err(0, '');
        IntlCalendar::__int32s('IntlGregorianCalendar::createFromDate', [$year, $month, $dayOfMonth]);
        return IntlCalendar::__wrap(self::__dated('IntlGregorianCalendar::createFromDate', [$year, $month, $dayOfMonth]));
    }
    public static function createFromDateTime(int $year, int $month, int $dayOfMonth, int $hour, int $minute, ?int $second = null): static {
        __intl_err(0, '');
        IntlCalendar::__int32s('IntlGregorianCalendar::createFromDateTime', [$year, $month, $dayOfMonth, $hour, $minute, $second]);
        return IntlCalendar::__wrap(self::__dated('IntlGregorianCalendar::createFromDateTime', [$year, $month, $dayOfMonth, $hour, $minute, $second]));
    }
    public function setGregorianChange(float $timestamp): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } return $this->__setGregorianChange('IntlGregorianCalendar::setGregorianChange', $timestamp); }
    public function __setGregorianChange($fn, $ms) {
        $this->__reset();
        return __cal(13, $this->__h, $ms) === false ? $this->__fail($fn, 'Call to ICU method has failed') : true;
    }
    public function getGregorianChange(): float { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } $this->__reset(); return __cal(12, $this->__h); }
    public function isLeapYear(int $year): bool { if ($this->__h === 0) { throw new Error('Found unconstructed IntlCalendar'); } $this->__reset(); return __cal(6, $this->__h, 4, $year, 0) === 1; }
}

function intlcal_create_instance($timezone = null, ?string $locale = null): ?IntlCalendar { return IntlCalendar::__create('intlcal_create_instance', $timezone, $locale); }
function intlcal_get_keyword_values_for_locale(string $keyword, string $locale, bool $onlyCommon): IntlIterator|false {
    return IntlCalendar::getKeywordValuesForLocale($keyword, $locale, $onlyCommon);
}
function intlcal_get_now(): float { return IntlCalendar::getNow(); }
function intlcal_get_available_locales(): array { return IntlCalendar::getAvailableLocales(); }
function intlcal_get(IntlCalendar $calendar, int $field): int|false { return $calendar->__get('intlcal_get', $field); }
function intlcal_get_time(IntlCalendar $calendar): float|false { return $calendar->__getTime('intlcal_get_time'); }
function intlcal_set_time(IntlCalendar $calendar, float $timestamp): bool { return $calendar->__setTime('intlcal_set_time', $timestamp); }
function intlcal_add(IntlCalendar $calendar, int $field, int $value): bool { return $calendar->__add('intlcal_add', $field, $value); }
function intlcal_set_time_zone(IntlCalendar $calendar, $timezone): bool { return $calendar->__setTimeZone('intlcal_set_time_zone', $timezone); }
function intlcal_after(IntlCalendar $calendar, IntlCalendar $other): bool { return $calendar->__cmp('intlcal_after', $other, 1); }
function intlcal_before(IntlCalendar $calendar, IntlCalendar $other): bool { return $calendar->__cmp('intlcal_before', $other, -1); }
function intlcal_set(IntlCalendar $calendar, int $year, int $month, ?int $dayOfMonth = null, ?int $hour = null, ?int $minute = null, ?int $second = null): true {
    __deprecated_from_caller('Function intlcal_set() is deprecated since 8.4, use IntlCalendar::set(), IntlCalendar::setDate(), or IntlCalendar::setDateTime() instead');
    return $calendar->__set('intlcal_set', array_slice(func_get_args(), 1));
}
function intlcal_roll(IntlCalendar $calendar, int $field, $value): bool { return $calendar->__roll('intlcal_roll', $field, $value); }
function intlcal_clear(IntlCalendar $calendar, ?int $field = null): true { return $calendar->__clear('intlcal_clear', $field); }
function intlcal_field_difference(IntlCalendar $calendar, float $timestamp, int $field): int|false {
    return $calendar->__fieldDifference('intlcal_field_difference', $timestamp, $field);
}
function intlcal_get_actual_maximum(IntlCalendar $calendar, int $field): int|false { return $calendar->__limit('intlcal_get_actual_maximum', 5, $field); }
function intlcal_get_actual_minimum(IntlCalendar $calendar, int $field): int|false { return $calendar->__limit('intlcal_get_actual_minimum', 4, $field); }
function intlcal_get_day_of_week_type(IntlCalendar $calendar, int $dayOfWeek): int|false { return $calendar->__dowQuery('intlcal_get_day_of_week_type', 2, $dayOfWeek); }
function intlcal_get_first_day_of_week(IntlCalendar $calendar): int|false { return $calendar->getFirstDayOfWeek(); }
function intlcal_get_least_maximum(IntlCalendar $calendar, int $field): int|false { return $calendar->__limit('intlcal_get_least_maximum', 3, $field); }
function intlcal_get_greatest_minimum(IntlCalendar $calendar, int $field): int|false { return $calendar->__limit('intlcal_get_greatest_minimum', 2, $field); }
function intlcal_get_locale(IntlCalendar $calendar, int $type): string|false { return $calendar->__getLocale('intlcal_get_locale', $type); }
function intlcal_get_maximum(IntlCalendar $calendar, int $field): int|false { return $calendar->__limit('intlcal_get_maximum', 1, $field); }
function intlcal_get_minimal_days_in_first_week(IntlCalendar $calendar): int|false { return $calendar->getMinimalDaysInFirstWeek(); }
function intlcal_set_minimal_days_in_first_week(IntlCalendar $calendar, int $days): true { return $calendar->__setMinimalDays('intlcal_set_minimal_days_in_first_week', $days); }
function intlcal_get_minimum(IntlCalendar $calendar, int $field): int|false { return $calendar->__limit('intlcal_get_minimum', 0, $field); }
function intlcal_get_time_zone(IntlCalendar $calendar): IntlTimeZone|false { return $calendar->getTimeZone(); }
function intlcal_get_type(IntlCalendar $calendar): string { return $calendar->getType(); }
function intlcal_get_weekend_transition(IntlCalendar $calendar, int $dayOfWeek): int|false { return $calendar->__dowQuery('intlcal_get_weekend_transition', 3, $dayOfWeek); }
function intlcal_in_daylight_time(IntlCalendar $calendar): bool { return $calendar->__query('intlcal_in_daylight_time', 0) === 1; }
function intlcal_is_lenient(IntlCalendar $calendar): bool { return $calendar->isLenient(); }
function intlcal_is_set(IntlCalendar $calendar, int $field): bool { return $calendar->__isSet('intlcal_is_set', $field); }
function intlcal_is_equivalent_to(IntlCalendar $calendar, IntlCalendar $other): bool { return $calendar->__equiv('intlcal_is_equivalent_to', $other); }
function intlcal_is_weekend(IntlCalendar $calendar, ?float $timestamp = null): bool { return $calendar->__isWeekend('intlcal_is_weekend', $timestamp); }
function intlcal_set_first_day_of_week(IntlCalendar $calendar, int $dayOfWeek): true { return $calendar->__setFirstDayOfWeek('intlcal_set_first_day_of_week', $dayOfWeek); }
function intlcal_set_lenient(IntlCalendar $calendar, bool $lenient): true { return $calendar->setLenient($lenient); }
function intlcal_get_repeated_wall_time_option(IntlCalendar $calendar): int { return $calendar->getRepeatedWallTimeOption(); }
function intlcal_equals(IntlCalendar $calendar, IntlCalendar $other): bool { return $calendar->__cmp('intlcal_equals', $other, 0); }
function intlcal_get_skipped_wall_time_option(IntlCalendar $calendar): int { return $calendar->getSkippedWallTimeOption(); }
function intlcal_set_repeated_wall_time_option(IntlCalendar $calendar, int $option): true { return $calendar->__setWallTime('intlcal_set_repeated_wall_time_option', 3, $option); }
function intlcal_set_skipped_wall_time_option(IntlCalendar $calendar, int $option): true { return $calendar->__setWallTime('intlcal_set_skipped_wall_time_option', 4, $option); }
function intlcal_from_date_time(DateTime|string $datetime, ?string $locale = null): ?IntlCalendar { return IntlCalendar::__fromDateTime('intlcal_from_date_time', $datetime, $locale); }
function intlcal_to_date_time(IntlCalendar $calendar): DateTime|false { return $calendar->__toDateTime('intlcal_to_date_time'); }
function intlcal_get_error_code(IntlCalendar $calendar): int|false { return $calendar->getErrorCode(); }
function intlcal_get_error_message(IntlCalendar $calendar): string|false { return $calendar->getErrorMessage(); }
function intlgregcal_create_instance($timezoneOrYear = null, $localeOrMonth = null, $day = null, $hour = null, $minute = null, $second = null): ?IntlGregorianCalendar {
    __deprecated_from_caller('Function intlgregcal_create_instance() is deprecated since 8.4, use IntlGregorianCalendar::__construct(), IntlGregorianCalendar::createFromDate(), or IntlGregorianCalendar::createFromDateTime() instead');
    return IntlGregorianCalendar::__procedural(func_get_args());
}
function intlgregcal_set_gregorian_change(IntlGregorianCalendar $calendar, float $timestamp): bool { return $calendar->__setGregorianChange('intlgregcal_set_gregorian_change', $timestamp); }
function intlgregcal_get_gregorian_change(IntlGregorianCalendar $calendar): float { return $calendar->getGregorianChange(); }
function intlgregcal_is_leap_year(IntlGregorianCalendar $calendar, int $year): bool { return $calendar->isLeapYear($year); }

class ResourceBundle implements IteratorAggregate, Countable {
    private $__h = 0;
    private $__ec = 0;
    private $__em = '';
    private static $__quiet = null;

    public function __construct(?string $locale, ?string $bundle, bool $fallback = true) {
        $fn = self::$__quiet ?? 'ResourceBundle::__construct';
        $quiet = self::$__quiet !== null;
        self::$__quiet = null;
        if ($this->__h !== 0) { throw new Error('ResourceBundle object is already constructed'); }
        // A nested table/array adopting its handle (resourcebundle_extract_value).
        if (is_int($fn)) { $this->__h = $fn; return; }
        __intl_err(0, '');
        $locale ??= Locale::__default();
        $msg = null; $code = U_ILLEGAL_ARGUMENT_ERROR;
        if (strlen($locale) > INTL_MAX_LOCALE_LEN) {
            $msg = 'Locale string too long, should be no longer than ' . INTL_MAX_LOCALE_LEN . ' characters';
        } else {
            $r = __rb(0, 0, $bundle, $locale, $fallback);
            if ($r === false) { $msg = 'Cannot load libICU resource bundle'; $code = __intl_status(); }
            elseif (!$fallback && ($r[1] === -128 || $r[1] === -127)) {
                __intl_free($r[0]);
                $msg = "Cannot load libICU resource '" . ($bundle ?? '(default data)') . "' without fallback from " . $locale . ' to ' . $r[2];
                $code = $r[1];
            } else {
                $this->__h = $r[0];
                // A fallback/default warning stays visible (INTL_CTOR_CHECK_STATUS).
                if ($r[1] < 0) { $this->__ec = $r[1]; __intl_err_raw($r[1], ''); }
                return;
            }
        }
        __intl_err($code, $fn . '(): ' . $msg);
        if (!$quiet) { throw new IntlException($fn . '(): ' . $msg); }
    }
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    public static function __adopt($h) {
        self::$__quiet = $h;
        return new ResourceBundle(null, null);
    }
    public static function create(?string $locale, ?string $bundle, bool $fallback = true): ?ResourceBundle {
        return self::__create('ResourceBundle::create', $locale, $bundle, $fallback);
    }
    public static function __create($fn, $locale, $bundle, $fallback) {
        self::$__quiet = $fn;
        $b = new ResourceBundle($locale, $bundle, $fallback);
        return $b->__h === 0 ? null : $b;
    }
    public function __set_err($fn, $code, $msg) {
        $this->__ec = $code;
        $this->__em = $fn . '(): ' . $msg;
        __intl_err($code, $this->__em);
    }
    // resourcebundle_extract_value.
    public function __extract($fn, $e) {
        [, $ty, $v] = $e;
        if ($ty === 0) { return $v; }
        if ($ty === 1) { $this->__ec = 0; $this->__em = ''; return self::__adopt($v); }
        if ($ty === 3) { $this->__set_err($fn, $v[0], 'Failed to retrieve ' . $v[1] . ' value'); return false; }
        $this->__set_err($fn, U_ILLEGAL_ARGUMENT_ERROR, 'Unknown resource type');
        return false;
    }
    // resourcebundle_array_fetch.
    public function __fetch($fn, $index, $fallback) {
        __intl_err(0, '');
        $this->__ec = 0; $this->__em = '';
        $what = is_int($index) ? (string)$index : "'" . $index . "'";
        $e = __rb(2, $this->__h, $index);
        if ($e === false) {
            $this->__set_err($fn, __intl_status(), 'Cannot load resource element ' . $what);
            return null;
        }
        if (!$fallback && ($e[0] === -128 || $e[0] === -127)) {
            if ($e[1] === 1) { __intl_free($e[2]); }
            $this->__set_err($fn, $e[0], 'Cannot load element ' . $what . ' without fallback from to (null)');
            return null;
        }
        return $this->__extract($fn, $e);
    }
    // The dimension read handler: errors carry the active function's name.
    public function __dimGet($offset) {
        if (is_string($offset)) {
            if ($offset === '') { throw new ValueError('Offset must not be empty'); }
        } elseif (!is_int($offset)) {
            throw new TypeError('Cannot access offset of type ' . get_debug_type($offset) . ' on ResourceBundle');
        }
        $f = debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2)[1] ?? [];
        $fn = isset($f['function']) ? (isset($f['class']) ? $f['class'] . '::' : '') . $f['function'] : 'main';
        if (is_int($offset) && ($offset < -2147483648 || $offset > 2147483647)) {
            throw new ValueError('Index must be between -2147483648 and 2147483647');
        }
        return $this->__fetch($fn, $offset, true);
    }
    public function get(string|int $index, bool $fallback = true): mixed { if ($this->__h === 0) { throw new Error('Found unconstructed ResourceBundle'); } return $this->__getAt('ResourceBundle::get', $index, $fallback, 1); }
    public function __getAt($fn, $index, $fallback, $n) {
        if ($index === '') { throw new ValueError($fn . '(): Argument #' . $n . ' ($index) must not be empty'); }
        if (is_int($index) && ($index < -2147483648 || $index > 2147483647)) {
            throw new ValueError($fn . '(): Argument #' . $n . ' ($index) index must be between -2147483648 and 2147483647');
        }
        return $this->__fetch($fn, $index, $fallback);
    }
    public function count(): int { if ($this->__h === 0) { throw new Error('Found unconstructed ResourceBundle'); } return __rb(1, $this->__h); }
    public static function getLocales(string $bundle): array|false { return self::__locales('ResourceBundle::getLocales', $bundle); }
    public static function __locales($fn, $bundle) {
        __intl_err(0, '');
        $r = __rb(4, 0, $bundle === '' ? null : $bundle);
        if ($r === false) { __intl_err(__intl_status(), $fn . '(): Cannot fetch locales list'); }
        return $r;
    }
    public function getIterator(): Iterator { if ($this->__h === 0) { throw new Error('Found unconstructed ResourceBundle'); } return InternalIterator::__makeRb($this); }
    // One step of the bundle iterator: [key, value] or null past the end.
    public function __iterAt($i) {
        $r = __rb(3, $this->__h, $i, $this->__ec);
        if ($r === false) { return null; }
        $f = debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 3)[2] ?? [];
        $fn = isset($f['function']) ? (isset($f['class']) ? $f['class'] . '::' : '') . $f['function'] : 'main';
        return [$r[0] ?? $i, $this->__extract($fn, $r[1])];
    }
    public function getErrorCode(): int { __intl_err(0, ''); return $this->__ec; }
    public function getErrorMessage(): string {
        __intl_err(0, '');
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

function resourcebundle_create(?string $locale, ?string $bundle, bool $fallback = true): ?ResourceBundle {
    return ResourceBundle::__create('resourcebundle_create', $locale, $bundle, $fallback);
}
function resourcebundle_get(ResourceBundle $bundle, string|int $index, bool $fallback = true): mixed {
    return $bundle->__getAt('resourcebundle_get', $index, $fallback, 2);
}
function resourcebundle_count(ResourceBundle $bundle): int { return $bundle->count(); }
function resourcebundle_locales(string $bundle): array|false { return ResourceBundle::__locales('resourcebundle_locales', $bundle); }
function resourcebundle_get_error_code(ResourceBundle $bundle): int { return $bundle->getErrorCode(); }
function resourcebundle_get_error_message(ResourceBundle $bundle): string { return $bundle->getErrorMessage(); }

class IntlListFormatter {
    const TYPE_AND = 0; const TYPE_OR = 1; const TYPE_UNITS = 2;
    const WIDTH_WIDE = 0; const WIDTH_SHORT = 1; const WIDTH_NARROW = 2;
    private $__h = 0;
    private $__ec = 0;
    private $__em = '';
    public function __construct(string $locale, int $type = self::TYPE_AND, int $width = self::WIDTH_WIDE) {
        if (strlen($locale) > INTL_MAX_LOCALE_LEN) {
            throw new ValueError('IntlListFormatter::__construct(): Argument #1 ($locale) must be less than or equal to ' . INTL_MAX_LOCALE_LEN . ' characters');
        }
        if ($type < 0 || $type > 2) {
            throw new ValueError('IntlListFormatter::__construct(): Argument #2 ($type) must be one of IntlListFormatter::TYPE_AND, IntlListFormatter::TYPE_OR, or IntlListFormatter::TYPE_UNITS');
        }
        if ($width < 0 || $width > 2) {
            throw new ValueError('IntlListFormatter::__construct(): Argument #3 ($width) must be one of IntlListFormatter::WIDTH_WIDE, IntlListFormatter::WIDTH_SHORT, or IntlListFormatter::WIDTH_NARROW');
        }
        __intl_err(0, '');
        $this->__h = __intl_misc(1, 0, $locale === '' ? Locale::__default() : $locale, $type, $width);
        if ($this->__h === 0) {
            __intl_err(__intl_status(), 'IntlListFormatter::__construct(): Constructor failed');
            throw new IntlException('IntlListFormatter::__construct(): Constructor failed');
        }
    }
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    public function format(array $strings): string|false {
        $this->__ec = 0; $this->__em = ''; __intl_err(0, '');
        $items = [];
        foreach ($strings as $v) { $items[] = (string)$v; }
        $r = __intl_misc(2, $this->__h, $items);
        if ($r === false) {
            $this->__ec = __intl_status();
            $this->__em = 'IntlListFormatter::format(): ' . ($this->__ec === U_INVALID_CHAR_FOUND ? 'Failed to convert string to UTF-16' : 'Failed to format list');
            __intl_err($this->__ec, $this->__em);
        }
        return $r;
    }
    public function getErrorCode(): int { return $this->__ec; }
    public function getErrorMessage(): string {
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

class IntlDatePatternGenerator {
    private $__h = 0;
    private static $__quiet = null;
    public function __construct(?string $locale = null) {
        $fn = self::$__quiet ?? 'IntlDatePatternGenerator::__construct';
        $quiet = self::$__quiet !== null;
        self::$__quiet = null;
        __intl_err(0, '');
        $locale = ($locale === null || $locale === '') ? Locale::__default() : $locale;
        $msg = null;
        if (strlen($locale) > INTL_MAX_LOCALE_LEN) {
            $msg = 'Locale string too long, should be no longer than ' . INTL_MAX_LOCALE_LEN . ' characters'; $code = U_ILLEGAL_ARGUMENT_ERROR;
        } else {
            $this->__h = __intl_misc(3, 0, $locale);
            if ($this->__h === 0) { $msg = 'Error creating DateTimePatternGenerator'; $code = __intl_status(); }
        }
        if ($msg !== null) {
            __intl_err($code, $fn . '(): ' . $msg);
            if (!$quiet) { throw new IntlException($fn . '(): ' . $msg); }
        }
    }
    public function __destruct() { if ($this->__h !== 0) { __intl_free($this->__h); } }
    public function __clone() { if ($this->__h === 0) { throw new Error('Cannot clone uninitialized IntlDatePatternGenerator'); }
        $h = __intl_clone($this->__h);
        $this->__h = $h;
        if ($h === 0) { throw new Error('Cannot clone object of class IntlDatePatternGenerator'); }
    }
    public static function create(?string $locale = null): ?IntlDatePatternGenerator {
        self::$__quiet = 'IntlDatePatternGenerator::create';
        $g = new IntlDatePatternGenerator($locale);
        return $g->__h === 0 ? null : $g;
    }
    public function getBestPattern(string $skeleton): string|false { if ($this->__h === 0) { throw new Error('Found unconstructed IntlDatePatternGenerator'); }
        __intl_err(0, '');
        if (!mb_check_encoding($skeleton, 'UTF-8')) {
            __intl_err(U_INVALID_CHAR_FOUND, 'IntlDatePatternGenerator::getBestPattern(): Skeleton is not a valid UTF-8 string');
            return false;
        }
        $r = __intl_misc(4, $this->__h, $skeleton);
        if ($r === false) { __intl_err(__intl_status(), 'IntlDatePatternGenerator::getBestPattern(): Error retrieving pattern'); }
        return $r;
    }
}
function locale_add_likely_subtags(string $locale): string|false { return Locale::__likely('locale_add_likely_subtags', $locale, true); }
function locale_minimize_subtags(string $locale): string|false { return Locale::__likely('locale_minimize_subtags', $locale, false); }

class UConverter {
    const REASON_UNASSIGNED = 0; const REASON_ILLEGAL = 1; const REASON_IRREGULAR = 2; const REASON_RESET = 3;
    const REASON_CLOSE = 4; const REASON_CLONE = 5; const UNSUPPORTED_CONVERTER = -1; const SBCS = 0; const DBCS = 1;
    const MBCS = 2; const LATIN_1 = 3; const UTF8 = 4; const UTF16_BigEndian = 5; const UTF16_LittleEndian = 6;
    const UTF32_BigEndian = 7; const UTF32_LittleEndian = 8; const EBCDIC_STATEFUL = 9; const ISO_2022 = 10;
    const LMBCS_1 = 11; const LMBCS_2 = 12; const LMBCS_3 = 13; const LMBCS_4 = 14; const LMBCS_5 = 15; const LMBCS_6 = 16;
    const LMBCS_8 = 17; const LMBCS_11 = 18; const LMBCS_16 = 19; const LMBCS_17 = 20; const LMBCS_18 = 21; const LMBCS_19 = 22;
    const LMBCS_LAST = 22; const HZ = 23; const SCSU = 24; const ISCII = 25; const US_ASCII = 26; const UTF7 = 27;
    const BOCU1 = 28; const UTF16 = 29; const UTF32 = 30; const CESU8 = 31; const IMAP_MAILBOX = 32;

    private $__src = 0;
    private $__dst = 0;
    private $__ec = 0;
    private $__em = '';
    // An exception a callback threw: later callbacks are skipped, it is
    // rethrown when the conversion returns (zend_call_known_fcc semantics).
    private $__x = null;

    public function __construct(?string $destination_encoding = null, ?string $source_encoding = null) {
        __intl_err(0, '');
        $n = func_num_args();
        // Omitted means "utf-8"; an explicit null opens ICU's default converter.
        $src = $n >= 2 ? $source_encoding : 'utf-8';
        $dst = $n >= 1 ? $destination_encoding : 'utf-8';
        // ext/intl forces intl.use_exceptions on (and error_level off) here.
        $amb = null;
        if ($this->__setEnc('UConverter::__construct', false, $src, $amb)) {
            $this->__setEnc('UConverter::__construct', true, $dst, $amb);
        }
        if ($amb !== null) { throw new IntlException($amb); }
    }
    public function __destruct() {
        foreach ([$this->__src, $this->__dst] as $h) {
            if ($h !== 0) { $this->__events(4); __intl_free($h); }
        }
    }
    public function __clone() {
        $this->__ec = 0; $this->__em = '';
        foreach (['__src', '__dst'] as $p) {
            if ($this->$p === 0) { continue; }
            $h = __intl_clone($this->$p);
            if ($h === 0) { throw new Error('Failed to clone UConverter'); }
            $this->$p = $h;
            $this->__events(5);
        }
    }
    public function __sub() { return get_class($this) !== 'UConverter'; }
    public function __reset() { $this->__ec = 0; $this->__em = ''; __intl_err(0, ''); }
    // php_converter_throw_failure: object + global error (prefixed).
    public function __fail($fn, $code, $msg) {
        $this->__ec = $code;
        $this->__em = $fn . '(): ' . $msg;
        __intl_err($code, $this->__em);
        return false;
    }
    public static function __ufail($code) { return 'returned error ' . $code . ': ' . intl_error_name($code); }
    // php_converter_set_encoding on the object ($amb collects the constructor's
    // pending exception: there every intl error throws).
    public function __setEnc($fn, $dest, $enc, &$amb = false) {
        $ctor = $amb !== false;
        $r = __ucnv(0, 0, $enc, $this->__sub());
        if ($r === false) {
            $st = __intl_status();
            if ($ctor) {
                $this->__ec = $st; $this->__em = $fn . '(): ' . self::__ufail($st);
                __intl_err_raw($st, $this->__em);
                $amb ??= $fn . '(): ' . self::__ufail($st);
                return false;
            }
            return $this->__fail($fn, $st, self::__ufail($st));
        }
        [$h, $st] = $r;
        if ($st === -122) {
            $m = $fn . '(): Ambiguous encoding specified, using ' . __ucnv(1, $h);
            if ($ctor) { __intl_err_raw($st, $m); $amb ??= $m; } else { __intl_err($st, $m); }
        }
        $old = $dest ? $this->__dst : $this->__src;
        if ($dest) { $this->__dst = $h; } else { $this->__src = $h; }
        if ($old !== 0) { $this->__events(4); __intl_free($old); }
        return true;
    }
    public static function __openStatic($fn, $enc) {
        $r = __ucnv(0, 0, $enc, false);
        if ($r === false) {
            $st = __intl_status();
            __intl_err($st, $fn . '(): Error setting encoding: ' . $st . ' - ' . intl_error_name($st));
            return 0;
        }
        if ($r[1] === -122) { __intl_err(-122, $fn . '(): Ambiguous encoding specified, using ' . __ucnv(1, $r[0])); }
        return $r[0];
    }

    // ---- subclass callbacks (ICU stops at each error, the prelude calls back) ----
    // A reset/close/clone event on one converter: toU then fromU callback.
    public function __events($reason) {
        if (!$this->__sub()) { return; }
        $this->__cb(true, $reason, '', '', 0, 'UConverter::convert');
        $this->__cb(false, $reason, [], 0, 0, 'UConverter::convert');
    }
    public function __call_cb($to, $reason, $a, $b, &$e) {
        return $to ? $this->toUCallback($reason, $a, $b, $e) : $this->fromUCallback($reason, $a, $b, $e);
    }
    // One callback: [error after it, items to append].
    public function __cb($to, $reason, $a, $b, $err, $fn) {
        if ($this->__x !== null) { return [$err, []]; }
        $e = $err;
        try {
            $r = $this->__call_cb($to, $reason, $a, $b, $e);
        } catch (Throwable $t) {
            $this->__x = $t;
            return [is_int($e) ? $e : $err, []];
        }
        $items = [];
        $this->__flat($to, $r, $reason > 2, $items, $fn);
        return [is_int($e) ? $e : $err, $items];
    }
    // php_converter_append_{to,from}Unicode_target; outside a conversion
    // (reset/close/clone) the target has no room.
    public function __flat($to, $v, $full, &$items, $fn) {
        if ($v === null) { return; }
        if (is_int($v)) {
            if ($to && ($v < 0 || $v > 0x10FFFF)) {
                $this->__fail($fn, U_ILLEGAL_ARGUMENT_ERROR, sprintf('Invalid codepoint U+%04x', $v));
                return;
            }
            $need = ($to && $v > 0xFFFF) ? 2 : 1;
        } elseif (is_string($v)) {
            if ($v === '') { return; }
            $need = $to ? 1 : strlen($v);
        } elseif (is_array($v)) {
            foreach ($v as $x) { $this->__flat($to, $x, $full, $items, $fn); }
            return;
        } else {
            $this->__fail($fn, U_ILLEGAL_ARGUMENT_ERROR, ($to ? 'toUCallback' : 'fromUCallback') . '() specified illegal type for substitution character');
            return;
        }
        if ($full) {
            $this->__fail($fn, U_BUFFER_OVERFLOW_ERROR, 'Buffer overrun ' . $need . ' bytes needed, 0 available');
            return;
        }
        $items[] = $v;
    }
    // One ucnv_toUChars / ucnv_fromUChars run: [session, error].
    public function __pass($to, $cnv, $input, $fn) {
        $sid = __ucnv(10, $cnv, $to ? 0 : 1, $input);
        $this->__cb($to, 3, $to ? '' : [], $to ? '' : 0, 0, $fn);
        while (true) {
            $st = __ucnv(11, $sid);
            if ($st === false) { $e = __intl_status(); __ucnv(13, $sid); return [0, $e]; }
            if ($st[0] === 0) { return [$sid, 0]; }
            [, $reason, $err, $bytes, $cps, $cp, $rest] = $st;
            [$err, $items] = $to ? $this->__cb(true, $reason, $rest, $bytes, $err, $fn)
                                 : $this->__cb(false, $reason, $cps, $cp, $err, $fn);
            if ($items !== []) { __ucnv(12, $sid, $items); }
            if ($err > 0) { __ucnv(13, $sid); return [0, $err]; }
        }
    }
    // php_converter_do_convert (preflight + real pass in each direction).
    public function __do($d, $s, $str, $fn) {
        if ($s === 0 || $d === 0) { return $this->__fail($fn, 27, 'Internal converters not initialized'); }
        if (!$this->__sub()) {
            $r = __ucnv(5, $d, $s, $str);
            if ($r === false) { $st = __intl_status(); return $this->__fail($fn, $st, self::__ufail($st)); }
            return $r;
        }
        $r = false; $t = 0; $f = 0;
        [$p, $err] = $this->__pass(true, $s, $str, $fn);
        if ($p !== 0) { __ucnv(13, $p); }
        if ($err <= 0) { [$t, $err] = $this->__pass(true, $s, $str, $fn); }
        if ($err <= 0) { [$p, $err] = $this->__pass(false, $d, $t, $fn); if ($p !== 0) { __ucnv(13, $p); } }
        if ($err <= 0) { [$f, $err] = $this->__pass(false, $d, $t, $fn); }
        if ($f !== 0) { $r = __ucnv(14, $f); __ucnv(13, $f); }
        if ($t !== 0) { __ucnv(13, $t); }
        if ($err > 0) { $r = $this->__fail($fn, $err, self::__ufail($err)); }
        if ($this->__x !== null) { $x = $this->__x; $this->__x = null; throw $x; }
        return $r;
    }
    // php_converter_default_callback.
    public function __default($reason, &$error) {
        if ($reason > 2) { return null; }
        if ($this->__src === 0) {
            $this->__fail('UConverter::convert', 27, 'Source Converter has not been initialized yet');
            $error = 27;
            return "\x1a";
        }
        $r = __ucnv(3, $this->__src);
        if ($r === false) {
            $st = __intl_status();
            $this->__fail('UConverter::convert', $st, self::__ufail($st));
            $error = $st;
            return "\x1a";
        }
        $error = 0;
        return $r;
    }

    public function toUCallback(int $reason, string $source, string $codeUnits, &$error) { return $this->__default($reason, $error); }
    public function fromUCallback(int $reason, array $source, int $codePoint, &$error) { return $this->__default($reason, $error); }
    public function convert(string $str, bool $reverse = false) {
        $this->__reset();
        return $reverse ? $this->__do($this->__src, $this->__dst, $str, 'UConverter::convert')
                        : $this->__do($this->__dst, $this->__src, $str, 'UConverter::convert');
    }
    public static function transcode(string $str, string $toEncoding, string $fromEncoding, ?array $options = null) {
        __intl_err(0, '');
        $fn = 'UConverter::transcode';
        $s = self::__openStatic($fn, $fromEncoding);
        $d = $s === 0 ? 0 : self::__openStatic($fn, $toEncoding);
        $ret = false;
        if ($d !== 0) {
            $err = 0;
            foreach (['from_subst' => $s, 'to_subst' => $d] as $k => $h) {
                if ($err <= 0 && $options !== null && isset($options[$k]) && is_string($options[$k])) {
                    $v = $options[$k];
                    $err = __ucnv(4, $h, substr($v, 0, strlen($v) & 0x7F)) === false ? __intl_status() : 0;
                }
            }
            if ($err <= 0) {
                $ret = __ucnv(5, $d, $s, $str);
                if ($ret === false) { $err = __intl_status(); }
            }
            if ($err > 0) { __intl_err($err, $fn . '(): ' . self::__ufail($err)); $ret = false; }
        }
        if ($s !== 0) { __intl_free($s); }
        if ($d !== 0) { __intl_free($d); }
        return $ret;
    }
    public function getSourceEncoding() { return $this->__name('UConverter::getSourceEncoding', $this->__src); }
    public function getDestinationEncoding() { return $this->__name('UConverter::getDestinationEncoding', $this->__dst); }
    public function __name($fn, $h) {
        $this->__reset();
        if ($h === 0) { return null; }
        $r = __ucnv(1, $h);
        if ($r === false) { $st = __intl_status(); return $this->__fail($fn, $st, self::__ufail($st)); }
        return $r;
    }
    public function setSourceEncoding(string $encoding) { $this->__reset(); return $this->__setEnc('UConverter::setSourceEncoding', false, $encoding); }
    public function setDestinationEncoding(string $encoding) { $this->__reset(); return $this->__setEnc('UConverter::setDestinationEncoding', true, $encoding); }
    public function getSourceType() { $this->__reset(); return $this->__src === 0 ? null : __ucnv(2, $this->__src); }
    public function getDestinationType() { $this->__reset(); return $this->__dst === 0 ? null : __ucnv(2, $this->__dst); }
    public function getSubstChars() {
        $this->__reset();
        if ($this->__src === 0) { return null; }
        $r = __ucnv(3, $this->__src);
        if ($r === false) { $st = __intl_status(); return $this->__fail('UConverter::getSubstChars', $st, self::__ufail($st)); }
        return $r;
    }
    public function setSubstChars(string $chars) {
        $this->__reset();
        $fn = 'UConverter::setSubstChars';
        $ok = true;
        foreach ([[$this->__src, 'Source'], [$this->__dst, 'Destination']] as [$h, $what]) {
            if ($h === 0) { $this->__fail($fn, 27, $what . ' Converter has not been initialized yet'); $ok = false; continue; }
            if (__ucnv(4, $h, $chars) === false) { $st = __intl_status(); $this->__fail($fn, $st, self::__ufail($st)); $ok = false; }
        }
        return $ok;
    }
    public static function reasonText(int $reason) {
        __intl_err(0, '');
        $n = ['REASON_UNASSIGNED', 'REASON_ILLEGAL', 'REASON_IRREGULAR', 'REASON_RESET', 'REASON_CLOSE', 'REASON_CLONE'];
        if ($reason < 0 || $reason > 5) {
            throw new ValueError('UConverter::reasonText(): Argument #1 ($reason) must be a UConverter::REASON_* constant');
        }
        return $n[$reason];
    }
    public static function getAvailable() { __intl_err(0, ''); return __ucnv(6, 0); }
    public static function getAliases(string $name) {
        __intl_err(0, '');
        $r = __ucnv(7, 0, $name);
        if ($r === false) { $st = __intl_status(); __intl_err($st, 'UConverter::getAliases(): ' . self::__ufail($st)); }
        return $r;
    }
    public static function getStandards() {
        __intl_err(0, '');
        $r = __ucnv(8, 0);
        if ($r === false) { $st = __intl_status(); __intl_err($st, 'UConverter::getStandards(): ' . self::__ufail($st)); return null; }
        return $r;
    }
    public function getErrorCode() { return $this->__ec; }
    public function getErrorMessage() {
        return $this->__em === '' ? intl_error_name($this->__ec) : $this->__em . ': ' . intl_error_name($this->__ec);
    }
}

class Normalizer {
    const FORM_D = 4; const NFD = 4; const FORM_KD = 8; const NFKD = 8; const FORM_C = 16; const NFC = 16;
    const FORM_KC = 32; const NFKC = 32; const FORM_KC_CF = 48; const NFKC_CF = 48;
    public static function normalize(string $string, int $form = Normalizer::FORM_C): string|false {
        return self::__normalize('Normalizer::normalize', $string, $form);
    }
    public static function __form($fn, $form) {
        if ($form !== 4 && $form !== 8 && $form !== 16 && $form !== 32 && $form !== 48) {
            throw new ValueError($fn . '(): Argument #2 ($form) must be a a valid normalization form');
        }
    }
    public static function __normalize($fn, $string, $form) {
        __intl_err(0, '');
        self::__form($fn, $form);
        $r = __norm(0, $string, $form);
        if ($r === false) {
            $st = __intl_status();
            __intl_err($st, $fn . '(): ' . ($st === U_INVALID_CHAR_FOUND ? 'Error converting input string to UTF-16' : 'Error normalizing string'));
        }
        return $r;
    }
    public static function isNormalized(string $string, int $form = Normalizer::FORM_C): bool {
        return self::__isNormalized('Normalizer::isNormalized', $string, $form);
    }
    public static function __isNormalized($fn, $string, $form) {
        __intl_err(0, '');
        self::__form($fn, $form);
        $r = __norm(1, $string, $form);
        if ($r === false && ($st = __intl_status()) !== 0) {
            __intl_err($st, $fn . '(): ' . ($st === U_INVALID_CHAR_FOUND ? 'Error converting string to UTF-16.' : 'Error testing if string is the given normalization form.'));
        }
        return $r;
    }
    public static function getRawDecomposition(string $string, int $form = Normalizer::FORM_C): ?string {
        return self::__raw('Normalizer::getRawDecomposition', $string, $form);
    }
    public static function __raw($fn, $string, $form) {
        __intl_err(0, '');
        $r = __norm(2, $string, $form);
        if ($r[0] === 2) { return $r[1]; }
        __intl_err(U_ILLEGAL_ARGUMENT_ERROR, $fn . '(): ' . ($r[0] === 0
            ? 'Input string must be exactly one UTF-8 encoded code point long.' : 'Code point out of range'));
        return null;
    }
}

function normalizer_normalize(string $string, int $form = Normalizer::FORM_C): string|false { return Normalizer::__normalize('normalizer_normalize', $string, $form); }
function normalizer_is_normalized(string $string, int $form = Normalizer::FORM_C): bool { return Normalizer::__isNormalized('normalizer_is_normalized', $string, $form); }
function normalizer_get_raw_decomposition(string $string, int $form = Normalizer::FORM_C): ?string { return Normalizer::__raw('normalizer_get_raw_decomposition', $string, $form); }

// php_intl_idn_handoff / php_intl_idn_to_46 (UTS #46 on ICU's uidna).
function __idn_handoff($fn, $domain, $flags, $variant, &$info, $ascii, $withInfo) {
    __intl_err(0, '');
    if ($domain === '') { throw new ValueError($fn . '(): Argument #1 ($domain) must not be empty'); }
    if ($variant !== INTL_IDNA_VARIANT_UTS46) {
        throw new ValueError($fn . '(): Argument #2 ($flags) must be INTL_IDNA_VARIANT_UTS46');
    }
    if ($withInfo) { $info = []; } // zend_try_array_init before the conversion
    $r = __idn($domain, $flags, $ascii);
    if ($r === null) { return false; }
    if ($r === false) { __intl_err(__intl_status(), $fn . '(): failed to convert name'); return false; }
    if ($withInfo) {
        $info = ['result' => $r[0], 'isTransitionalDifferent' => $r[1], 'errors' => $r[2]];
    }
    return $r[2] === 0 ? $r[0] : false;
}
function idn_to_ascii(string $domain, int $flags = IDNA_DEFAULT, int $variant = INTL_IDNA_VARIANT_UTS46, &$idna_info = null): string|false {
    return __idn_handoff('idn_to_ascii', $domain, $flags, $variant, $idna_info, true, func_num_args() > 3);
}
function idn_to_utf8(string $domain, int $flags = IDNA_DEFAULT, int $variant = INTL_IDNA_VARIANT_UTS46, &$idna_info = null): string|false {
    return __idn_handoff('idn_to_utf8', $domain, $flags, $variant, $idna_info, false, func_num_args() > 3);
}
