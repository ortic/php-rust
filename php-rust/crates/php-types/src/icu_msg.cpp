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
#include <unicode/gregocal.h>
#include <unicode/strenum.h>
#include <unicode/locid.h>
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

void *phpr_msg_open(const UChar *pat, int32_t len, const char *loc, UParseError *pe, UErrorCode *st) {
    MessageFormat *mf = new MessageFormat(UnicodeString(pat, len), Locale(loc), *pe, *st);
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
// patterns (ICU's own arg type list), int64 for named ones; every other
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
        int32_t kind = 0;
        switch (p.getArgType()) {
        case UMSGPAT_ARG_TYPE_SIMPLE: {
            UnicodeString type = mp.getSubstring(mp.getPart(i + 2));
            UnicodeString style, raw;
            if (mp.getPart(i + 3).getType() == UMSGPAT_PART_TYPE_ARG_STYLE) {
                raw = mp.getSubstring(mp.getPart(i + 3));
                style = raw;
                style.trim();
            }
            if (type.caseCompare(UnicodeString("number"), 0) == 0) {
                // Numbered: ICU's own arg type list (int32); named: ext/intl's
                // exact "integer" style → int64 (truncates "1.5 str" → 1).
                if (!named) kind = style.caseCompare(UnicodeString("integer"), 0) == 0 ? 2 : 1;
                else kind = raw == UnicodeString("integer") ? 3 : 1;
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
        // A repeated argument keeps its first entry; a named one declared with
        // another type is ext/intl's "Inconsistent types" (umsg_parse_format).
        int32_t prev = -1;
        for (size_t j = 0; j < seen.size(); j++) if (seen[j] == name) prev = kinds[j];
        if (prev >= 0) {
            if (named && prev != kind) { *st = U_ARGUMENT_TYPE_MISMATCH; return 0; }
            continue;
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

// ---- IntlTimeZone: stateless helpers keyed by zone ID ----

static int32_t put(const UnicodeString &s, UChar *out, int32_t cap, UErrorCode *st) {
    return s.extract(out, cap, *st);
}

// info[0..6]: rawOffset, dstSavings, useDaylightTime, raw at date, dst at
// date, getOffset failed (0/1). Returns the zone's own ID (Etc/Unknown for
// an unknown one).
int32_t phpr_tz_info(const UChar *id, int32_t len, double date, int32_t local, int32_t *info, UChar *out,
                     int32_t cap, UErrorCode *st) {
    std::unique_ptr<TimeZone> tz(TimeZone::createTimeZone(UnicodeString(id, len)));
    info[0] = tz->getRawOffset();
    info[1] = tz->getDSTSavings();
    info[2] = tz->useDaylightTime() ? 1 : 0;
    UErrorCode e = U_ZERO_ERROR;
    int32_t raw = 0, dst = 0;
    tz->getOffset(date, local != 0, raw, dst, e);
    info[3] = raw;
    info[4] = dst;
    info[5] = U_FAILURE(e) ? 1 : 0;
    UnicodeString r;
    tz->getID(r);
    return put(r, out, cap, st);
}

int32_t phpr_tz_display(const UChar *id, int32_t len, int32_t daylight, int32_t style, const char *loc, UChar *out,
                        int32_t cap, UErrorCode *st) {
    std::unique_ptr<TimeZone> tz(TimeZone::createTimeZone(UnicodeString(id, len)));
    UnicodeString r;
    tz->getDisplayName(daylight != 0, static_cast<TimeZone::EDisplayType>(style), Locale(loc), r);
    return put(r, out, cap, st);
}

int32_t phpr_tz_same(const UChar *a, int32_t al, const UChar *b, int32_t bl) {
    std::unique_ptr<TimeZone> x(TimeZone::createTimeZone(UnicodeString(a, al)));
    std::unique_ptr<TimeZone> y(TimeZone::createTimeZone(UnicodeString(b, bl)));
    return x->hasSameRules(*y) ? 1 : 0;
}

// op 0 getEquivalentID(n), 1 getCanonicalID (*flag = isSystemID), 2
// getRegion (ASCII into out), 3 getIanaID, 4 getWindowsID, 5
// getIDForWindowsID(region), 6 TZ data version, 7 countEquivalentIDs (in
// *flag). Returns the length; *st carries ICU's status.
int32_t phpr_tz_str(int32_t op, const UChar *id, int32_t len, int32_t n, const char *region, int32_t *flag,
                    UChar *out, int32_t cap, UErrorCode *st) {
    UnicodeString in(id, len), r;
    switch (op) {
    case 0: r = TimeZone::getEquivalentID(in, n); break;
    case 1: {
        UBool sys = false;
        TimeZone::getCanonicalID(in, r, sys, *st);
        *flag = sys ? 1 : 0;
        break;
    }
    case 2: {
        char buf[8] = {0};
        int32_t l = TimeZone::getRegion(in, buf, 3, *st);
        if (U_FAILURE(*st)) return 0;
        r = UnicodeString(buf, l > 3 ? 3 : l, US_INV);
        break;
    }
    case 3: TimeZone::getIanaID(in, r, *st); break;
    case 4: TimeZone::getWindowsID(in, r, *st); break;
    case 5: TimeZone::getIDForWindowsID(in, region, r, *st); break;
    case 6: r = UnicodeString(TimeZone::getTZDataVersion(*st), -1, US_INV); break;
    default: *flag = TimeZone::countEquivalentIDs(in); return 0;
    }
    if (U_FAILURE(*st)) return 0;
    UErrorCode e = U_ZERO_ERROR;
    return r.extract(out, cap, e);
}

// Enumerations, NUL-separated into out (-needed when too small). kind 0 all,
// 1 country, 2 raw offset, 3 typed (type, optional region/offset).
int32_t phpr_tz_enum(int32_t kind, const char *region, int32_t offset, int32_t type, int32_t has_offset, UChar *out,
                     int32_t cap, UErrorCode *st) {
    std::unique_ptr<StringEnumeration> en;
    switch (kind) {
    case 0: en.reset(TimeZone::createEnumeration(*st)); break;
    case 1: en.reset(TimeZone::createEnumerationForRegion(region, *st)); break;
    case 2: en.reset(TimeZone::createEnumerationForRawOffset(offset, *st)); break;
    default: {
        int32_t off = offset;
        en.reset(TimeZone::createTimeZoneIDEnumeration(static_cast<USystemTimeZoneType>(type), region,
                                                       has_offset ? &off : nullptr, *st));
    }
    }
    if (U_FAILURE(*st) || !en) return 0;
    int32_t pos = 0;
    while (const UnicodeString *s = en->snext(*st)) {
        if (U_FAILURE(*st)) return 0;
        if (pos + s->length() + 1 <= cap) {
            UErrorCode e = U_ZERO_ERROR;
            s->extract(out + pos, cap - pos, e);
            out[pos + s->length()] = 0;
        }
        pos += s->length() + 1;
    }
    return pos <= cap ? pos : -pos;
}

// IntlGregorianCalendar::isLeapYear: a UCalendar* is an icu::Calendar*.
int32_t phpr_cal_is_leap(void *cal, int32_t year) {
    auto *g = dynamic_cast<GregorianCalendar *>(reinterpret_cast<Calendar *>(cal));
    return g != nullptr && g->isLeapYear(year) ? 1 : 0;
}

} // extern "C"
