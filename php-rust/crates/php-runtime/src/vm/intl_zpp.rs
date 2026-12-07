//! ext/intl clears its global error BEFORE parsing arguments in most of its
//! functions (`*_METHOD_INIT_VARS` / `intl_error_reset(NULL)` precede zpp), so
//! a TypeError or ArgumentCountError from a bad call leaves
//! `intl_get_error_code()` at 0 there, while the others keep the previous
//! error. The prelude's typed parameters fail before its body runs, so the VM
//! does that reset for the names php 8.5 measurably resets (lowercase, sorted;
//! methods included through their stub `@alias`).

use super::*;

static RESET: &[&str] = &[
    "collator::__construct", "collator::asort", "collator::compare", "collator::create",
    "collator::getattribute", "collator::geterrorcode", "collator::geterrormessage", "collator::getlocale",
    "collator::getsortkey", "collator::getstrength", "collator::setattribute", "collator::setstrength",
    "collator::sort", "collator::sortwithsortkeys", "collator_asort", "collator_compare", "collator_create",
    "collator_get_attribute", "collator_get_error_code", "collator_get_error_message", "collator_get_locale",
    "collator_get_sort_key", "collator_get_strength", "collator_set_attribute", "collator_set_strength",
    "collator_sort", "collator_sort_with_sort_keys", "datefmt_create", "datefmt_format",
    "datefmt_get_calendar", "datefmt_get_calendar_object", "datefmt_get_datetype", "datefmt_get_error_code",
    "datefmt_get_error_message", "datefmt_get_locale", "datefmt_get_pattern", "datefmt_get_timetype",
    "datefmt_get_timezone", "datefmt_get_timezone_id", "datefmt_is_lenient", "datefmt_localtime",
    "datefmt_parse", "datefmt_set_calendar", "datefmt_set_lenient", "datefmt_set_pattern",
    "datefmt_set_timezone", "idn_to_ascii", "idn_to_utf8", "intlbreakiterator::createcharacterinstance",
    "intlbreakiterator::createcodepointinstance", "intlbreakiterator::createlineinstance",
    "intlbreakiterator::createsentenceinstance", "intlbreakiterator::createtitleinstance",
    "intlbreakiterator::createwordinstance", "intlcal_add", "intlcal_after", "intlcal_before",
    "intlcal_clear", "intlcal_create_instance", "intlcal_equals", "intlcal_field_difference",
    "intlcal_from_date_time", "intlcal_get", "intlcal_get_actual_maximum", "intlcal_get_actual_minimum",
    "intlcal_get_available_locales", "intlcal_get_day_of_week_type", "intlcal_get_error_code",
    "intlcal_get_error_message", "intlcal_get_first_day_of_week", "intlcal_get_greatest_minimum",
    "intlcal_get_keyword_values_for_locale", "intlcal_get_least_maximum", "intlcal_get_locale",
    "intlcal_get_maximum", "intlcal_get_minimal_days_in_first_week", "intlcal_get_minimum", "intlcal_get_now",
    "intlcal_get_repeated_wall_time_option", "intlcal_get_skipped_wall_time_option", "intlcal_get_time",
    "intlcal_get_time_zone", "intlcal_get_type", "intlcal_get_weekend_transition", "intlcal_in_daylight_time",
    "intlcal_is_equivalent_to", "intlcal_is_lenient", "intlcal_is_set", "intlcal_is_weekend", "intlcal_roll",
    "intlcal_set", "intlcal_set_first_day_of_week", "intlcal_set_lenient",
    "intlcal_set_minimal_days_in_first_week", "intlcal_set_repeated_wall_time_option",
    "intlcal_set_skipped_wall_time_option", "intlcal_set_time", "intlcal_set_time_zone",
    "intlcal_to_date_time", "intlcalendar::add", "intlcalendar::after", "intlcalendar::before",
    "intlcalendar::clear", "intlcalendar::createinstance", "intlcalendar::equals",
    "intlcalendar::fielddifference", "intlcalendar::fromdatetime", "intlcalendar::get",
    "intlcalendar::getactualmaximum", "intlcalendar::getactualminimum", "intlcalendar::getavailablelocales",
    "intlcalendar::getdayofweektype", "intlcalendar::geterrorcode", "intlcalendar::geterrormessage",
    "intlcalendar::getfirstdayofweek", "intlcalendar::getgreatestminimum",
    "intlcalendar::getkeywordvaluesforlocale", "intlcalendar::getleastmaximum", "intlcalendar::getlocale",
    "intlcalendar::getmaximum", "intlcalendar::getminimaldaysinfirstweek", "intlcalendar::getminimum",
    "intlcalendar::getnow", "intlcalendar::getrepeatedwalltimeoption",
    "intlcalendar::getskippedwalltimeoption", "intlcalendar::gettime", "intlcalendar::gettimezone",
    "intlcalendar::gettype", "intlcalendar::getweekendtransition", "intlcalendar::indaylighttime",
    "intlcalendar::isequivalentto", "intlcalendar::islenient", "intlcalendar::isset",
    "intlcalendar::isweekend", "intlcalendar::roll", "intlcalendar::setfirstdayofweek",
    "intlcalendar::setlenient", "intlcalendar::setminimaldaysinfirstweek",
    "intlcalendar::setrepeatedwalltimeoption", "intlcalendar::setskippedwalltimeoption",
    "intlcalendar::settime", "intlcalendar::todatetime", "intldateformatter::__construct",
    "intldateformatter::create", "intldateformatter::format", "intldateformatter::getcalendar",
    "intldateformatter::getcalendarobject", "intldateformatter::getdatetype",
    "intldateformatter::geterrorcode", "intldateformatter::geterrormessage", "intldateformatter::getlocale",
    "intldateformatter::getpattern", "intldateformatter::gettimetype", "intldateformatter::gettimezone",
    "intldateformatter::gettimezoneid", "intldateformatter::islenient", "intldateformatter::localtime",
    "intldateformatter::parse", "intldateformatter::setcalendar", "intldateformatter::setlenient",
    "intldateformatter::setpattern", "intldatepatterngenerator::__construct",
    "intldatepatterngenerator::create", "intlgregcal_create_instance", "intlgregcal_get_gregorian_change",
    "intlgregcal_is_leap_year", "intlgregcal_set_gregorian_change", "intlgregoriancalendar::__construct",
    "intlgregoriancalendar::createfromdate", "intlgregoriancalendar::createfromdatetime",
    "intlgregoriancalendar::getgregorianchange", "intlgregoriancalendar::isleapyear",
    "intlgregoriancalendar::setgregorianchange", "intlrulebasedbreakiterator::__construct",
    "intltimezone::countequivalentids", "intltimezone::createdefault", "intltimezone::createenumeration",
    "intltimezone::createtimezone", "intltimezone::createtimezoneidenumeration",
    "intltimezone::fromdatetimezone", "intltimezone::getcanonicalid", "intltimezone::getdisplayname",
    "intltimezone::getdstsavings", "intltimezone::getequivalentid", "intltimezone::geterrorcode",
    "intltimezone::geterrormessage", "intltimezone::getgmt", "intltimezone::getianaid", "intltimezone::getid",
    "intltimezone::getoffset", "intltimezone::getrawoffset", "intltimezone::getregion",
    "intltimezone::gettzdataversion", "intltimezone::getunknown", "intltimezone::hassamerules",
    "intltimezone::todatetimezone", "intltimezone::usedaylighttime", "intltz_count_equivalent_ids",
    "intltz_create_default", "intltz_create_enumeration", "intltz_create_time_zone",
    "intltz_create_time_zone_id_enumeration", "intltz_from_date_time_zone", "intltz_get_canonical_id",
    "intltz_get_display_name", "intltz_get_dst_savings", "intltz_get_equivalent_id", "intltz_get_error_code",
    "intltz_get_error_message", "intltz_get_gmt", "intltz_get_iana_id", "intltz_get_id", "intltz_get_offset",
    "intltz_get_raw_offset", "intltz_get_region", "intltz_get_tz_data_version", "intltz_get_unknown",
    "intltz_has_same_rules", "intltz_to_date_time_zone", "intltz_use_daylight_time", "locale::canonicalize",
    "locale::composelocale", "locale::filtermatches", "locale::getallvariants", "locale::getdisplaylanguage",
    "locale::getdisplayname", "locale::getdisplayregion", "locale::getdisplayscript",
    "locale::getdisplayvariant", "locale::getkeywords", "locale::getprimarylanguage", "locale::getregion",
    "locale::getscript", "locale::lookup", "locale::parselocale", "locale_canonicalize", "locale_compose",
    "locale_filter_matches", "locale_get_all_variants", "locale_get_display_language",
    "locale_get_display_name", "locale_get_display_region", "locale_get_display_script",
    "locale_get_display_variant", "locale_get_keywords", "locale_get_primary_language", "locale_get_region",
    "locale_get_script", "locale_lookup", "locale_parse", "messageformatter::__construct",
    "messageformatter::create", "messageformatter::format", "messageformatter::getlocale",
    "messageformatter::getpattern", "messageformatter::parse", "messageformatter::setpattern",
    "msgfmt_create", "msgfmt_format", "msgfmt_get_locale", "msgfmt_get_pattern", "msgfmt_parse",
    "msgfmt_set_pattern", "normalizer::getrawdecomposition", "normalizer::isnormalized",
    "normalizer::normalize", "normalizer_get_raw_decomposition", "normalizer_is_normalized",
    "normalizer_normalize", "numberformatter::__construct", "numberformatter::create",
    "numberformatter::format", "numberformatter::formatcurrency", "numberformatter::getattribute",
    "numberformatter::geterrorcode", "numberformatter::geterrormessage", "numberformatter::getlocale",
    "numberformatter::getpattern", "numberformatter::getsymbol", "numberformatter::gettextattribute",
    "numberformatter::parse", "numberformatter::parsecurrency", "numberformatter::setattribute",
    "numberformatter::setpattern", "numberformatter::setsymbol", "numberformatter::settextattribute",
    "numfmt_create", "numfmt_format", "numfmt_format_currency", "numfmt_get_attribute",
    "numfmt_get_error_code", "numfmt_get_error_message", "numfmt_get_locale", "numfmt_get_pattern",
    "numfmt_get_symbol", "numfmt_get_text_attribute", "numfmt_parse", "numfmt_parse_currency",
    "numfmt_set_attribute", "numfmt_set_pattern", "numfmt_set_symbol", "numfmt_set_text_attribute",
    "resourcebundle::__construct", "resourcebundle::count", "resourcebundle::create",
    "resourcebundle::geterrorcode", "resourcebundle::geterrormessage", "resourcebundle::getlocales",
    "resourcebundle_count", "resourcebundle_create", "resourcebundle_get_error_code",
    "resourcebundle_get_error_message", "resourcebundle_locales", "spoofchecker::__construct",
    "transliterator::create", "transliterator::createfromrules", "transliterator::createinverse",
    "transliterator::geterrorcode", "transliterator::geterrormessage", "transliterator::listids",
    "transliterator::transliterate", "transliterator_create", "transliterator_create_from_rules",
    "transliterator_create_inverse", "transliterator_get_error_code", "transliterator_get_error_message",
    "transliterator_list_ids", "transliterator_transliterate", "uconverter::__construct",
];

impl Vm<'_> {
    /// Reset ext/intl's global error when prelude callee `f` is one of the
    /// functions that does so before zpp.
    pub(super) fn intl_zpp_reset(&mut self, f: &Func) {
        if f.file.as_ref() != b"prelude" {
            return;
        }
        let name = self.qualified_callee_name(f).to_ascii_lowercase();
        if RESET.binary_search(&name.as_str()).is_err() {
            return;
        }
        if let Some(crate::builtin::Builtin::Value(b)) = self.registry.get(&b"__intl_err_raw"[..]) {
            let b = *b;
            let _ = self.run_value_builtin(b, &[Zval::Long(0), Zval::Str(PhpStr::new(Vec::new()))], 0);
        }
    }
}
