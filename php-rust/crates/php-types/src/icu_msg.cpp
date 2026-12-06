// ext/intl's MessageFormatter needs ICU's C++ MessageFormat: the C API
// (umsg_*) is varargs-only and positional, while PHP passes named arguments
// as an array (ext/intl itself uses the C++ API in msgformat_helpers.cpp).
// This shim exposes the few calls icuio.rs needs as plain C functions.

#include <memory>
#include <vector>

#include <unicode/datefmt.h>
#include <unicode/fmtable.h>
#include <unicode/messagepattern.h>
#include <unicode/msgfmt.h>
#include <unicode/rbbi.h>
#include <unicode/timezone.h>

using namespace icu;

extern "C" {

// One argument / parse result. kind: 0 string, 1 double, 2 int32,
// 3 int64, 4 date (UDate millis in d).
struct PhprMsgArg {
    int32_t kind;
    double d;
    int64_t i;
    const UChar *s;
    int32_t slen;
};

void *phpr_msg_open(const UChar *pat, int32_t len, const char *loc, UErrorCode *st) {
    UParseError pe;
    MessageFormat *mf = new MessageFormat(UnicodeString(pat, len), Locale(loc), pe, *st);
    if (U_FAILURE(*st)) {
        delete mf;
        return nullptr;
    }
    return mf;
}

void phpr_msg_close(void *m) { delete static_cast<MessageFormat *>(m); }

void *phpr_msg_clone(const void *m) { return static_cast<const MessageFormat *>(m)->clone(); }

void phpr_msg_apply(void *m, const UChar *pat, int32_t len, int32_t *line, int32_t *off, UErrorCode *st) {
    UParseError pe;
    pe.line = 0;
    pe.offset = 0;
    static_cast<MessageFormat *>(m)->applyPattern(UnicodeString(pat, len), pe, *st);
    *line = pe.line;
    *off = pe.offset;
}

const char *phpr_msg_locale(const void *m) { return static_cast<const MessageFormat *>(m)->getLocale().getName(); }

// The argument names (NUL-separated into `names`) and the kind ext/intl
// converts each to, from the pattern (umsg_get_arg_types): no type and
// select → string; date/time → date; number "integer" → int32 for numbered
// patterns (ICU's own arg type list), double for named ones; every other
// number/spellout/ordinal/duration/choice/plural/selectordinal → double.
// First occurrence wins. Returns the count, or -1 if a buffer is too small.
int32_t phpr_msg_args(const void *m, UChar *names, int32_t cap, int32_t *used, int32_t *kinds, int32_t maxn,
                      UErrorCode *st) {
    UnicodeString pat;
    static_cast<const MessageFormat *>(m)->toPattern(pat);
    MessagePattern mp(pat, nullptr, *st);
    if (U_FAILURE(*st)) return 0;
    bool named = mp.hasNamedArguments();
    std::vector<UnicodeString> seen;
    int32_t n = 0, pos = 0;
    for (int32_t i = 0; i < mp.countParts(); i++) {
        const MessagePattern::Part &p = mp.getPart(i);
        if (p.getType() != UMSGPAT_PART_TYPE_ARG_START) continue;
        UnicodeString name = mp.getSubstring(mp.getPart(i + 1));
        bool dup = false;
        for (auto &s : seen) dup = dup || s == name;
        if (dup) continue;
        int32_t kind = 0;
        switch (p.getArgType()) {
        case UMSGPAT_ARG_TYPE_SIMPLE: {
            UnicodeString type = mp.getSubstring(mp.getPart(i + 2));
            UnicodeString style;
            if (mp.getPart(i + 3).getType() == UMSGPAT_PART_TYPE_ARG_STYLE) {
                style = mp.getSubstring(mp.getPart(i + 3));
                style.trim();
            }
            if (type.caseCompare(UnicodeString("number"), 0) == 0) {
                kind = (!named && style.caseCompare(UnicodeString("integer"), 0) == 0) ? 2 : 1;
            } else if (type.caseCompare(UnicodeString("date"), 0) == 0 ||
                       type.caseCompare(UnicodeString("time"), 0) == 0) {
                kind = 4;
            } else {
                kind = 1;
            }
            break;
        }
        case UMSGPAT_ARG_TYPE_CHOICE:
        case UMSGPAT_ARG_TYPE_PLURAL:
        case UMSGPAT_ARG_TYPE_SELECTORDINAL:
            kind = 1;
            break;
        default:
            kind = 0;
        }
        if (n >= maxn || pos + name.length() + 1 > cap) return -1;
        name.extract(names + pos, cap - pos, *st);
        pos += name.length();
        names[pos++] = 0;
        kinds[n++] = kind;
        seen.push_back(name);
    }
    *used = pos;
    return n;
}

int32_t phpr_msg_format(const void *m, const UChar *names, int32_t namelen, const PhprMsgArg *a, int32_t n,
                        UChar *out, int32_t cap, UErrorCode *st) {
    std::vector<UnicodeString> nm;
    std::vector<Formattable> fa;
    int32_t start = 0;
    for (int32_t k = 0; k < namelen; k++) {
        if (names[k] == 0) {
            nm.emplace_back(names + start, k - start);
            start = k + 1;
        }
    }
    for (int32_t k = 0; k < n; k++) {
        switch (a[k].kind) {
        case 0: fa.emplace_back(UnicodeString(a[k].s, a[k].slen)); break;
        case 1: fa.emplace_back(a[k].d); break;
        case 2: fa.emplace_back(static_cast<int32_t>(a[k].i)); break;
        case 3: fa.emplace_back(static_cast<int64_t>(a[k].i)); break;
        default: fa.emplace_back(a[k].d, Formattable::kIsDate); break;
        }
    }
    if (static_cast<int32_t>(nm.size()) != n) {
        *st = U_ILLEGAL_ARGUMENT_ERROR;
        return 0;
    }
    UnicodeString res;
    static_cast<const MessageFormat *>(m)->format(nm.data(), fa.data(), n, res, *st);
    if (U_FAILURE(*st)) return 0;
    return res.extract(out, cap, *st);
}

PhprMsgArg *phpr_msg_parse(const void *m, const UChar *t, int32_t len, int32_t *count, UErrorCode *st) {
    *count = 0;
    Formattable *r = static_cast<const MessageFormat *>(m)->parse(UnicodeString(t, len), *count, *st);
    if (U_FAILURE(*st) || r == nullptr) {
        delete[] r;
        return nullptr;
    }
    PhprMsgArg *out = new PhprMsgArg[*count > 0 ? *count : 1];
    for (int32_t k = 0; k < *count; k++) {
        PhprMsgArg &o = out[k];
        o = PhprMsgArg{0, 0.0, 0, nullptr, 0};
        switch (r[k].getType()) {
        case Formattable::kDouble: o.kind = 1; o.d = r[k].getDouble(); break;
        case Formattable::kLong: o.kind = 2; o.i = r[k].getLong(); break;
        case Formattable::kInt64: o.kind = 3; o.i = r[k].getInt64(); break;
        case Formattable::kDate: o.kind = 4; o.d = r[k].getDate(); break;
        default: {
            UnicodeString s;
            r[k].getString(s);
            UChar *buf = new UChar[s.length() + 1];
            UErrorCode e = U_ZERO_ERROR;
            s.extract(buf, s.length() + 1, e);
            o.s = buf;
            o.slen = s.length();
        }
        }
    }
    delete[] r;
    return out;
}

void phpr_msg_parse_free(PhprMsgArg *a, int32_t n) {
    for (int32_t k = 0; k < n; k++) delete[] a[k].s;
    delete[] a;
}

// umsg_set_timezone: every date/time subformat gets PHP's default zone.
void phpr_msg_set_tz(void *m, const UChar *id, int32_t len) {
    int32_t cnt = 0;
    const Format **f = static_cast<MessageFormat *>(m)->getFormats(cnt);
    if (f == nullptr) return;
    std::unique_ptr<TimeZone> tz(TimeZone::createTimeZone(UnicodeString(id, len)));
    for (int32_t k = 0; k < cnt; k++) {
        DateFormat *df = dynamic_cast<DateFormat *>(const_cast<Format *>(f[k]));
        if (df != nullptr) df->setTimeZone(*tz);
    }
}

// IntlRuleBasedBreakIterator::getRules(): the C API has no accessor.
int32_t phpr_brk_rules(void *bi, UChar *out, int32_t cap, UErrorCode *st) {
    auto *rb = dynamic_cast<RuleBasedBreakIterator *>(reinterpret_cast<BreakIterator *>(bi));
    if (rb == nullptr) {
        *st = U_UNSUPPORTED_ERROR;
        return 0;
    }
    return rb->getRules().extract(out, cap, *st);
}

} // extern "C"
