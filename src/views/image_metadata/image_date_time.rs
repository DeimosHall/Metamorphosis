use gettextrs::gettext;
use gtk::{INVALID_LIST_POSITION, StringList, glib, prelude::*, subclass::prelude::*};

use adw::{
    prelude::{ActionRowExt, ComboRowExt},
    subclass::bin::BinImpl,
};
use derivative::Derivative;
use gtk_macros::CompositeTemplate;
use jiff::{Unit, Zoned};
use log::{debug, error};

use crate::{
    models::{
        metadata::{Metadata, changes::MetadataChanges},
        timezone::TIMEZONES,
    },
    views::image_metadata::text_field_accesors,
};

mod imp {
    use super::*;

    #[derive(Debug, CompositeTemplate, Derivative)]
    #[derivative(Default)]
    #[template(
        resource = "/dev/deimoshall/Metamorphosis/ui/views/image_metadata/image_date_time.ui"
    )]
    pub struct ImageDateTimeView {
        #[template_child]
        pub container: TemplateChild<gtk::Box>,

        // General fields
        #[template_child]
        pub general_fields_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub creation_date_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub creation_time_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub timezone_combo: TemplateChild<adw::ComboRow>,
        pub timezone_options: StringList,

        #[template_child]
        pub advanced_options_switch: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub advanced_revelear: TemplateChild<gtk::Revealer>,

        // Modify Date fields
        #[template_child]
        pub modify_date_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub sub_sec_time_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub offset_time_entry: TemplateChild<adw::EntryRow>,

        // Date Time Original fields
        #[template_child]
        pub date_time_original_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub sub_sec_time_original_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub offset_time_original_entry: TemplateChild<adw::EntryRow>,

        // Create Date fields
        #[template_child]
        pub create_date_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub sub_sec_time_digitized_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub offset_time_digitized_entry: TemplateChild<adw::EntryRow>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ImageDateTimeView {
        const NAME: &'static str = "ImageDateTimeView";
        type Type = super::ImageDateTimeView;
        type ParentType = adw::Bin;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ImageDateTimeView {}
    impl WidgetImpl for ImageDateTimeView {}
    impl BinImpl for ImageDateTimeView {}
}

glib::wrapper! {
    pub struct ImageDateTimeView(ObjectSubclass<imp::ImageDateTimeView>)
    @extends gtk::Widget, adw::Bin,
    @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl ImageDateTimeView {
    pub fn show(&self) {
        self.imp().container.set_visible(true);
    }

    pub fn hide(&self) {
        self.imp().container.set_visible(false);
    }

    // Getters and setters
    text_field_accesors! {
        creation_date => creation_date_entry,
        creation_time => creation_time_entry,
        // Modify Date fields
        modify_date => modify_date_entry,
        sub_sec_time => sub_sec_time_entry,
        offset_time => offset_time_entry,
        // Date Time Original fields
        date_time_original => date_time_original_entry,
        sub_sec_time_original => sub_sec_time_original_entry,
        offset_time_original => offset_time_original_entry,
        // Create Date fields
        create_date => create_date_entry,
        sub_sec_time_digitized => sub_sec_time_digitized_entry,
        offset_time_digitized => offset_time_digitized_entry,
    }

    fn timezone_combo(&self) -> &adw::ComboRow {
        &self.imp().timezone_combo
    }

    fn timezone_options(&self) -> &StringList {
        &self.imp().timezone_options
    }

    fn append_timezone_option(&self, option: &str) {
        self.timezone_options().append(option);
    }

    fn remove_invalid_timezone_option(&self) {
        let invalid_position = self.imp().timezone_options.find("Invalid");
        if invalid_position != INVALID_LIST_POSITION {
            debug!("Invalid position removed");
            self.timezone_options().remove(invalid_position);
        }
    }

    fn setup_advanced_switch_listener(&self) {
        let view = self.clone();
        self.imp()
            .advanced_options_switch
            .connect_active_notify(move |switch| {
                // Show/hide advanced options
                view.imp()
                    .advanced_revelear
                    .set_reveal_child(switch.is_active());
                // Enables/disables general fields
                view.imp()
                    .general_fields_group
                    .set_sensitive(!switch.is_active());
            });
    }

    /// Populates the StringList used in the timezone_combo
    /// with a "None" value at the beggining and the TIMEZONES
    /// after it
    fn setup_timezone_combo(&self) {
        self.append_timezone_option(&gettext("None"));

        for timezone in TIMEZONES.iter() {
            self.append_timezone_option(timezone);
        }

        self.timezone_combo()
            .set_model(Some(self.timezone_options()));
    }

    pub fn setup(&self) {
        self.setup_advanced_switch_listener();
        self.setup_timezone_combo();
    }

    /// Returns the selected timezone value from the combo list
    /// Should always be a valid value
    pub fn timezone(&self) -> Option<String> {
        let index = self.timezone_combo().selected();

        if let Some(timezone) = self.timezone_options().string(index) {
            return Some(timezone.to_string());
        }

        error!("Error getting timezone. Index {} out of bounds!", index);
        None
    }

    /// Sets the time zone value in the combo row
    /// Picks a value from the list based on the criteria:
    /// Empty -> "None"
    /// Valid -> One from the list
    /// Invalid -> "Invalid"
    pub fn set_timezone(&self, timezone: &str) {
        debug!("Setting time zone: '{}'", timezone);

        // If the dynamic "Invalid" option was added, remove it
        self.remove_invalid_timezone_option();

        if timezone.is_empty() {
            debug!("No time zone in metadata");
            let none_position = 0;
            self.timezone_combo().set_subtitle("");
            self.timezone_combo().set_selected(none_position);
            debug!("Set to '{}'", self.timezone().unwrap_or_default());
            return;
        }

        // Weird API that makes me validate against INVALID_LIST_POSITION
        let position = self.imp().timezone_options.find(timezone);

        if position != INVALID_LIST_POSITION {
            self.timezone_combo().set_subtitle("");
            self.timezone_combo().set_selected(position);
        } else {
            debug!("The '{}' time zone is not a valid value", timezone);
            self.imp().timezone_options.append(&gettext("Invalid"));
            let invalid_position = self.imp().timezone_options.find("Invalid");
            self.timezone_combo()
                .set_subtitle(&gettext("Invalid time zone found"));
            self.timezone_combo().set_selected(invalid_position);
        }
    }

    fn split_date_time(date_time: &str) -> Option<(&str, &str)> {
        date_time.split_once(' ')
    }

    fn join_date_time(date: &str, time: &str) -> String {
        format!("{} {}", date, time)
    }

    // TODO: maybe these methods should go in a trait
    /// Populate UI fields using exif data from the given file
    pub fn set_metadata(&self, metadata: &Metadata) {
        if let Some((creation_date, creation_time)) =
            ImageDateTimeView::split_date_time(metadata.date_time_original().unwrap_or_default())
        {
            self.set_creation_date(creation_date);
            self.set_creation_time(creation_time);
            self.set_timezone(metadata.offset_time_original().unwrap_or_default());
        }

        self.set_modify_date(metadata.modify_date().unwrap_or_default());
        self.set_date_time_original(metadata.date_time_original().unwrap_or_default());
        self.set_create_date(metadata.create_date().unwrap_or_default());

        if let Some(sub_sec_time) = metadata.sub_sec_time() {
            self.set_sub_sec_time(&sub_sec_time.to_string());
        } else {
            self.set_sub_sec_time("");
        }

        if let Some(sub_sec_time_original) = metadata.sub_sec_time_original() {
            self.set_sub_sec_time_original(&sub_sec_time_original.to_string());
        } else {
            self.set_sub_sec_time_original("");
        }

        if let Some(sub_sec_time_digitized) = metadata.sub_sec_time_digitized() {
            self.set_sub_sec_time_digitized(&sub_sec_time_digitized.to_string());
        } else {
            self.set_sub_sec_time_digitized("");
        }

        self.set_offset_time(metadata.offset_time().unwrap_or_default());
        self.set_offset_time_original(metadata.offset_time_original().unwrap_or_default());
        self.set_offset_time_digitized(metadata.offset_time_digitized().unwrap_or_default());
    }

    pub fn collect_changes(&self) -> MetadataChanges {
        if !self.imp().advanced_options_switch.is_active() {
            let date = self.creation_date();
            let time = self.creation_time();
            let date_time = ImageDateTimeView::join_date_time(date.as_str(), time.as_str());

            let now = Zoned::now().round(Unit::Second).expect("Should return now");
            let current_date = now.date().to_string().replace("-", ":");
            let current_time = now.time();
            let today = format!("{} {}", current_date, current_time);

            let local_offset = now.offset().to_string();

            // Append ":00" if for example, the given value is like "+05"
            let local_offset = if local_offset.len() <= 3 {
                format!("{}:00", local_offset)
            } else {
                local_offset
            };

            let selected_offset = self.timezone().unwrap_or_default();

            MetadataChanges::default()
                .set("AllDates".into(), date_time)
                .set("ModifyDate".into(), today) // Override with now after AllDates
                .set("OffsetTime".into(), local_offset)
                .set("OffsetTimeOriginal".into(), selected_offset.clone())
                .set("OffsetTimeDigitized".into(), selected_offset)
        } else {
            MetadataChanges::default()
                .set("ModifyDate".into(), self.modify_date())
                .set("DateTimeOriginal".into(), self.date_time_original())
                .set("CreateDate".into(), self.create_date())
                .set("SubSecTime".into(), self.sub_sec_time())
                .set("SubSecTimeOriginal".into(), self.sub_sec_time_original())
                .set("SubSecTimeDigitized".into(), self.sub_sec_time_digitized())
                .set("OffsetTime".into(), self.offset_time())
                .set("OffsetTimeOriginal".into(), self.offset_time_original())
                .set("OffsetTimeDigitized".into(), self.offset_time_digitized())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_date_time() {
        let date_time = "2026:09:10 16:41:04";
        let (date, time) = ImageDateTimeView::split_date_time(date_time).unwrap();
        assert_eq!(date, "2026:09:10");
        assert_eq!(time, "16:41:04");
    }

    #[test]
    fn joins_date_time() {
        let date = "2026:09:10";
        let time = "16:41:04";
        let date_time = ImageDateTimeView::join_date_time(date, time);
        assert_eq!(date_time, "2026:09:10 16:41:04");
    }
}
