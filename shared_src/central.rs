mod use_no_link_if_lite_on_nightly {
    #![allow(unexpected_cfgs)]
    #[cfg(feature = "lite_on_nightly")]
    use no_link as _;
}

#[doc(hidden)]
pub mod validate;

const _VERIFY_DEFAULT_FEATURE_IS_DISABLED: () = {
    #[cfg(feature = "default_feature")]
    compile_error!("Disable default features for `lite` crate. And there's more. Read the docs!");
};

use core::mem::MaybeUninit;

#[macro_export]
macro_rules! check_my_crate_manifest {
    ($( $param:tt ),*) => {
        const _: () = {
            $crate::internal_check_my_crate_manifest!( $( $param ),* )
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! internal_check_my_crate_manifest {
    (
        $( $param:tt ),*
    ) => {
        {
            // Branches of this macro _would_ be much easier if version_stream were a constant
            // instead. (And it was so at GIT commit b351e3b1e41dd5634496f25b8a0d4b79be51cfe6).
            // However, when version_stream is a variable, the branches are more re-usable.
            let version_stream = {
                // no need to use option_env!(..), because as per
                // https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates
                // "if one of these values is not provided in the manifest... set to the empty
                // string"
                const CARGO_PKG_VERSION_PATCH: &::core::primitive::str = ::core::env!("CARGO_PKG_VERSION_PATCH");
                $crate::central::validate::parse_version_patch(CARGO_PKG_VERSION_PATCH)
            };
            {
                const CARGO_PKG_VERSION: &::core::primitive::str =
                    ::core::env!("CARGO_PKG_VERSION");
                version_stream.assert_matches_metadata_part_of_version(CARGO_PKG_VERSION);
            }

            $crate::internal_check_my_crate_manifest!(@param version_stream, $( $param ),*);
        }
    };

    (@param $version_stream:expr, specifies_lite_on_nightly_feature

 $(, $param:tt )* ) => {{
        #![allow(unexpected_cfgs)]

        #[cfg(feature = "lite_on_nightly")]
        const LITE_ON_NIGHTLY_FEATURE_ENABLED: ::core::primitive::bool = true;
        #[cfg(not(feature = "lite_on_nightly"))]
        const LITE_ON_NIGHTLY_FEATURE_ENABLED: ::core::primitive::bool = false;

        $version_stream.assert_specifies_feature_lite_on_nightly_exactly_if(LITE_ON_NIGHTLY_FEATURE_ENABLED);

        $crate::internal_check_my_crate_manifest!(@param $version_stream, $( $param ),*);
    }};

    (@param $version_stream:expr, specifies_rust_version_only_for_lite_or_nightly
 $(, $param:tt )* ) => {{
        let rust_version_specified: ::core::primitive::bool = {
            const CARGO_PKG_RUST_VERSION: &::core::primitive::str = ::core::env!("CARGO_PKG_RUST_VERSION");
            !CARGO_PKG_RUST_VERSION.is_empty()
        };

        $version_stream.assert_specifies_rust_version_exactly_if(rust_version_specified);

        $crate::internal_check_my_crate_manifest!(@param $version_stream, $( $param ),*);
    }};

    (@param $version_stream:expr,) => {};
}

check_my_crate_manifest!(
    specifies_lite_on_nightly_feature,
    specifies_rust_version_only_for_lite_or_nightly
);
// The order doesn't matter
#[cfg(debug_assertions)]
check_my_crate_manifest!(
    specifies_rust_version_only_for_lite_or_nightly,
    specifies_lite_on_nightly_feature
);
#[cfg(debug_assertions)]
check_my_crate_manifest!(specifies_rust_version_only_for_lite_or_nightly);
#[cfg(debug_assertions)]
check_my_crate_manifest!(specifies_lite_on_nightly_feature);
#[cfg(debug_assertions)]
check_my_crate_manifest!();

pub const unsafe fn zst_value<T>() -> T {
    assert!(core::mem::size_of::<T>() == 0);
    unsafe { MaybeUninit::zeroed().assume_init() }
}
