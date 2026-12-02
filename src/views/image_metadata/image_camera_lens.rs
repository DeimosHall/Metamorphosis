use gtk::{glib, prelude::*, subclass::prelude::*};

use adw::subclass::bin::BinImpl;
use derivative::Derivative;
use gtk_macros::CompositeTemplate;

use crate::{
    models::metadata::{Metadata, changes::MetadataChanges},
    views::image_metadata::text_field_accesors,
};

mod imp {
    use super::*;

    #[derive(Debug, CompositeTemplate, Derivative, Default)]
    #[template(
        resource = "/dev/deimoshall/Metamorphosis/ui/views/image_metadata/image_camera_lens.ui"
    )]
    pub struct ImageCameraLensView {
        #[template_child]
        pub container: TemplateChild<gtk::Box>,

        // Device
        #[template_child]
        pub make_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub model_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub serial_number_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub owner_name_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub camera_serial_number_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub camera_firmware_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub camera_label_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub image_unique_id_entry: TemplateChild<adw::EntryRow>,

        // Lens
        #[template_child]
        pub lens_make_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub lens_model_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub lens_serial_number_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub lens_info_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub max_aperture_value_entry: TemplateChild<adw::EntryRow>,

        // Exposure Settings
        #[template_child]
        pub exposure_time_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub fnumber_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub exposure_program_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub iso_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub focal_length_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub exposure_compensation_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub metering_mode_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub flash_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub white_balance_entry: TemplateChild<adw::EntryRow>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ImageCameraLensView {
        const NAME: &'static str = "ImageCameraLensView";
        type Type = super::ImageCameraLensView;
        type ParentType = adw::Bin;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ImageCameraLensView {}
    impl WidgetImpl for ImageCameraLensView {}
    impl BinImpl for ImageCameraLensView {}
}

glib::wrapper! {
    pub struct ImageCameraLensView(ObjectSubclass<imp::ImageCameraLensView>)
    @extends gtk::Widget, adw::Bin,
    @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl ImageCameraLensView {
    pub fn show(&self) {
        self.imp().container.set_visible(true);
    }

    pub fn hide(&self) {
        self.imp().container.set_visible(false);
    }

    // Getters and setters
    text_field_accesors! {
        // Device
        make => make_entry,
        model => model_entry,
        serial_number => serial_number_entry,
        owner_name => owner_name_entry,
        camera_serial_number => camera_serial_number_entry,
        camera_firmware => camera_firmware_entry,
        camera_label => camera_label_entry,
        image_unique_id => image_unique_id_entry,
        // Lens
        lens_make => lens_make_entry,
        lens_model => lens_model_entry,
        lens_serial_number => lens_serial_number_entry,
        lens_info => lens_info_entry,
        max_aperture_value => max_aperture_value_entry,
        // Exposure Settings
        exposure_time => exposure_time_entry,
        fnumber => fnumber_entry,
        exposure_program => exposure_program_entry,
        iso => iso_entry,
        focal_length => focal_length_entry,
        exposure_compensation => exposure_compensation_entry,
        metering_mode => metering_mode_entry,
        flash => flash_entry,
        white_balance => white_balance_entry,
    }

    /// Returns the given value in String format if it is
    /// Some, returns an empty String otherwise.
    /// Useful to "clean" the UI fields when the previous
    /// image contains a field, but the new one doesn't.
    fn as_text<T: ToString>(value: Option<T>) -> String {
        value.map(|v| v.to_string()).unwrap_or_default()
    }

    pub fn set_metadata(&self, metadata: &Metadata) {
        self.set_make(metadata.make().unwrap_or_default());
        self.set_model(metadata.model().unwrap_or_default());
        self.set_serial_number(metadata.serial_number().unwrap_or_default());
        self.set_owner_name(metadata.owner_name().unwrap_or_default());
        self.set_camera_serial_number(metadata.camera_serial_number().unwrap_or_default());
        self.set_camera_firmware(metadata.camera_firmware().unwrap_or_default());
        self.set_camera_label(metadata.camera_label().unwrap_or_default());
        self.set_image_unique_id(metadata.image_unique_id().unwrap_or_default());

        self.set_lens_make(metadata.lens_make().unwrap_or_default());
        self.set_lens_model(metadata.lens_model().unwrap_or_default());
        self.set_lens_serial_number(metadata.lens_serial_number().unwrap_or_default());
        self.set_lens_info(metadata.lens_info().unwrap_or_default());

        self.set_max_aperture_value(&Self::as_text(metadata.max_aperture_value()));
        self.set_exposure_time(&Self::as_text(metadata.exposure_time()));
        self.set_fnumber(&Self::as_text(metadata.fnumber()));
        self.set_exposure_program(&Self::as_text(metadata.exposure_program()));
        self.set_iso(&Self::as_text(metadata.iso()));
        self.set_focal_length(&Self::as_text(metadata.focal_length()));
        self.set_exposure_compensation(&Self::as_text(metadata.exposure_compensation()));
        self.set_metering_mode(&Self::as_text(metadata.metering_mode()));
        self.set_flash(&Self::as_text(metadata.flash()));
        self.set_white_balance(&Self::as_text(metadata.white_balance()));
    }

    pub fn collect_changes(&self) -> MetadataChanges {
        MetadataChanges::default()
            // Device
            .set("Make".into(), self.make())
            .set("Model".into(), self.model())
            .set("SerialNumber".into(), self.serial_number())
            .set("OwnerName".into(), self.owner_name())
            .set("CameraSerialNumber".into(), self.camera_serial_number())
            .set("CameraFirmware".into(), self.camera_firmware())
            .set("CameraLabel".into(), self.camera_label())
            .set("ImageUniqueID".into(), self.image_unique_id())
            // Lens
            .set("LensMake".into(), self.lens_make())
            .set("LensModel".into(), self.lens_model())
            .set("LensSerialNumber".into(), self.lens_serial_number())
            .set("LensInfo".into(), self.lens_info())
            .set("MaxApertureValue".into(), self.max_aperture_value())
            // Exposure Settings
            .set("ExposureTime".into(), self.exposure_time())
            .set("FNumber".into(), self.fnumber())
            .set("ExposureProgram".into(), self.exposure_program())
            .set("ISO".into(), self.iso())
            .set("FocalLength".into(), self.focal_length())
            .set("ExposureCompensation".into(), self.exposure_compensation())
            .set("MeteringMode".into(), self.metering_mode())
            .set("Flash".into(), self.flash())
            .set("WhiteBalance".into(), self.white_balance())
    }
}
