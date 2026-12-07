// Copyright (c) 2013-2014 Sandstorm Development Group, Inc. and contributors
// Licensed under the MIT License:
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

// Enable this lint to catch violations in the generated code.
#![warn(elided_lifetimes_in_paths)]
#![allow(clippy::bool_assert_comparison, clippy::approx_constant)]

capnp::generated_code!(pub mod test_capnp);

pub mod foo {
    pub mod bar {
        capnp::generated_code!(pub mod in_submodule_capnp);
    }
}

pub mod baz {
    capnp::generated_code!(pub mod in_other_submodule_capnp);
}

pub mod test_default_parent_module {
    pub mod test_default_parent_module_inner {
        // In build.rs we specify this is the default parent module.
        capnp::generated_code!(pub mod test_default_parent_module_capnp);
    }

    // Put this in somewhere other than the default parent module, to test whether the `parentModule`
    // annotation successfully overrides the default.
    capnp::generated_code!(pub mod test_default_parent_module_override_capnp);
}

capnp::generated_code!(pub mod test_file_parent_module_base_capnp);

pub mod file_parent_module_api {
    // In build.rs this file alone is given this parent module.
    capnp::generated_code!(pub mod test_file_parent_module_api_capnp);
}

capnp::generated_code!(pub mod test_newtype_capnp);
capnp::generated_code!(pub mod test_newtype_import_capnp);
capnp::generated_code!(pub mod test_external_newtype_capnp);
capnp::generated_code!(pub mod test_newtype_evolution_v1_capnp);
capnp::generated_code!(pub mod test_newtype_evolution_v2_capnp);
capnp::generated_code!(pub mod test_schema_loader_protocol_capnp);

capnp::generated_code!(pub mod test_in_dir_capnp, "schema/test_in_dir_capnp.rs");

// The src_prefix gets stripped away, so the generated code ends up directly in OUT_DIR.
capnp::generated_code!(pub mod test_in_src_prefix_dir_capnp);

capnp::generated_code!(pub mod test_output_path_capnp, "inner-output-path/test_output_path_capnp.rs");

#[cfg(test)]
mod test_util;

#[cfg(test)]
mod brand_bindings;

#[cfg(test)]
mod dynamic;

#[cfg(test)]
mod newtype_evolution;

#[cfg(test)]
mod newtype_layout;

#[cfg(test)]
mod schema_loader;

#[cfg(test)]
mod tests {
    use crate::test_util::{CheckTestMessage, init_test_message};
    use capnp::message::ReaderOptions;
    use capnp::message::{self, TypedBuilder, TypedReader};
    use capnp::{Word, primitive_list, text};

    // like the unstable std::assert_matches::assert_matches but doesn't
    // require $left implement Debug
    macro_rules! assert_matches {
        ($left:expr_2021, $pattern:pat_param) => {
            match $left {
                $pattern => {}
                _ => panic!(
                    "assertion failed: {:?} does not match {:?}",
                    stringify!($left),
                    stringify!($pattern),
                ),
            }
        };
    }

    #[test]
    fn file_parent_module_resolves_imports_included_elsewhere() {
        use crate::file_parent_module_api::test_file_parent_module_api_capnp::api;

        // That this compiles is most of the test: `api` names `Base` at the crate root, where
        // it is included, not under `file_parent_module_api`.
        let mut message = message::Builder::new_default();
        let mut builder = message.init_root::<api::Builder<'_>>();
        builder.reborrow().init_base().set_value(7);
        let base: crate::test_file_parent_module_base_capnp::base::Reader<'_> =
            builder.into_reader().get_base().unwrap();
        assert_eq!(base.get_value(), 7);
    }

    #[test]
    fn field_subset_indexes_correctly() {
        use crate::test_capnp::field_subset_indexes_correctly;
        use capnp::{
            introspect::{Introspect, TypeVariant},
            schema::StructSchema,
        };

        let TypeVariant::Struct(schema) =
            field_subset_indexes_correctly::Owned::introspect().which()
        else {
            unreachable!()
        };
        let schema = StructSchema::new(schema);

        let subset = schema.get_non_union_fields().unwrap();
        let field = subset.get(0);
        assert_matches!(field.get_type().which(), TypeVariant::Text);
    }

    #[test]
    fn test_prim_list() {
        use crate::test_capnp::test_prim_list;

        // Make the first segment small to force allocation of a second segment.
        let mut message =
            message::Builder::new(message::HeapAllocator::new().first_segment_words(50));

        let mut test_prim_list = message.init_root::<test_prim_list::Builder<'_>>();
        assert_eq!(test_prim_list.has_bool_list(), false);
        assert_eq!(test_prim_list.has_void_list(), false);
        {
            {
                let mut uint8_list = test_prim_list.reborrow().init_uint8_list(100);
                for i in 0..uint8_list.len() {
                    uint8_list.set(i, i as u8);
                }
            }

            {
                let mut uint64_list = test_prim_list.reborrow().init_uint64_list(20);
                for i in 0..uint64_list.len() {
                    uint64_list.set(i, i as u64);
                }
            }

            {
                let mut bool_list = test_prim_list.reborrow().init_bool_list(65);

                bool_list.set(0, true);
                bool_list.set(1, true);
                bool_list.set(2, true);
                bool_list.set(3, true);
                bool_list.set(5, true);
                bool_list.set(8, true);
                bool_list.set(13, true);
                bool_list.set(64, true);

                assert!(bool_list.get(0));
                assert!(!bool_list.get(4));
                assert!(!bool_list.get(63));
                assert!(bool_list.get(64));
            }

            let mut void_list = test_prim_list.reborrow().init_void_list(1025);
            void_list.set(257, ());
        }
        assert_eq!(test_prim_list.has_bool_list(), true);
        assert_eq!(test_prim_list.has_void_list(), true);

        let test_prim_list_reader = test_prim_list.into_reader();
        let uint8_list = test_prim_list_reader.get_uint8_list().unwrap();
        for i in 0..uint8_list.len() {
            assert_eq!(uint8_list.get(i), i as u8);
        }
        let uint64_list = test_prim_list_reader.get_uint64_list().unwrap();
        for i in 0..uint64_list.len() {
            assert_eq!(uint64_list.get(i), i as u64);
        }

        assert_eq!(test_prim_list_reader.has_bool_list(), true);
        let bool_list = test_prim_list_reader.get_bool_list().unwrap();
        assert!(bool_list.get(0));
        assert!(bool_list.get(1));
        assert!(bool_list.get(2));
        assert!(bool_list.get(3));
        assert!(!bool_list.get(4));
        assert!(bool_list.get(5));
        assert!(!bool_list.get(6));
        assert!(!bool_list.get(7));
        assert!(bool_list.get(8));
        assert!(!bool_list.get(9));
        assert!(!bool_list.get(10));
        assert!(!bool_list.get(11));
        assert!(!bool_list.get(12));
        assert!(bool_list.get(13));
        assert!(!bool_list.get(63));
        assert!(bool_list.get(64));

        assert_eq!(test_prim_list_reader.get_void_list().unwrap().len(), 1025);
    }

    #[test]
    fn test_struct_list() {
        use crate::test_capnp::test_struct_list;

        let mut message = message::Builder::new(message::HeapAllocator::new());

        let mut test_struct_list = message.init_root::<test_struct_list::Builder<'_>>();

        test_struct_list.reborrow().init_struct_list(4);
        {
            let struct_list = test_struct_list.reborrow().get_struct_list().unwrap();
            struct_list.get(0).init_uint8_list(1).set(0, 5u8);
        }

        {
            let reader = test_struct_list.into_reader();
            assert_eq!(
                reader
                    .get_struct_list()
                    .unwrap()
                    .get(0)
                    .get_uint8_list()
                    .unwrap()
                    .get(0),
                5u8
            );
        }
    }

    #[test]
    fn test_blob() {
        use crate::test_capnp::test_blob;

        let mut message = message::Builder::new(message::HeapAllocator::new());
        let mut test_blob = message.init_root::<test_blob::Builder<'_>>();

        assert_eq!(test_blob.has_text_field(), false);
        test_blob.set_text_field("abcdefghi");
        assert_eq!(test_blob.has_text_field(), true);

        assert_eq!(test_blob.has_data_field(), false);
        test_blob.set_data_field(&[0u8, 1u8, 2u8, 3u8, 4u8]);
        assert_eq!(test_blob.has_data_field(), true);

        {
            let test_blob_reader = test_blob.reborrow_as_reader();

            assert_eq!(test_blob_reader.has_text_field(), true);
            assert_eq!(test_blob_reader.has_data_field(), true);

            assert_eq!(test_blob_reader.get_text_field().unwrap(), "abcdefghi");
            assert!(test_blob_reader.get_data_field().unwrap() == [0u8, 1u8, 2u8, 3u8, 4u8]);
        }

        {
            let mut text = test_blob.reborrow().init_text_field(10);
            assert_eq!(text, "\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
            text.push_str("aabbccddee");
        }

        test_blob.reborrow().init_data_field(7);
        assert!(
            test_blob.reborrow().into_reader().get_data_field().unwrap()
                == [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
        );
        {
            let data_builder = test_blob.reborrow().get_data_field().unwrap();
            for c in data_builder.iter_mut() {
                *c = 5;
            }
            data_builder[0] = 4u8;
        }

        assert_eq!(
            test_blob.reborrow().into_reader().get_text_field().unwrap(),
            "aabbccddee"
        );
        assert!(
            test_blob.reborrow().into_reader().get_data_field().unwrap()
                == [4u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8]
        );

        {
            test_blob.reborrow().get_data_field().unwrap()[2] = 10;
        }
        assert!(
            test_blob.into_reader().get_data_field().unwrap()
                == [4u8, 5u8, 10u8, 5u8, 5u8, 5u8, 5u8]
        );
    }

    #[test]
    fn test_big_struct() {
        use crate::test_capnp::test_big_struct;

        // Make the first segment small to force allocation of a second segment.
        let mut message =
            message::Builder::new(message::HeapAllocator::new().first_segment_words(5));

        let mut big_struct = message.init_root::<test_big_struct::Builder<'_>>();

        big_struct.set_bool_field(false);
        big_struct.set_int8_field(-128);
        big_struct.set_int16_field(0);
        big_struct.set_int32_field(1009);

        assert_eq!(big_struct.has_struct_field(), false);
        big_struct.reborrow().init_struct_field();
        assert_eq!(big_struct.has_struct_field(), true);
        {
            let mut inner = big_struct.reborrow().get_struct_field().unwrap();
            inner.set_float64_field(0.1234567);
            inner.set_bool_field_b(true);
        }

        big_struct.set_bool_field(true);

        let big_struct_reader = big_struct.into_reader();
        assert_eq!(big_struct_reader.has_struct_field(), true);
        assert_eq!(big_struct_reader.get_int8_field(), -128);
        assert_eq!(big_struct_reader.get_int32_field(), 1009);

        let inner_reader = big_struct_reader.get_struct_field().unwrap();
        assert!(!inner_reader.get_bool_field_a());
        assert!(inner_reader.get_bool_field_b());
        assert_eq!(inner_reader.get_float64_field(), 0.1234567);
    }

    #[test]
    fn test_complex_list() {
        use crate::test_capnp::{AnEnum, test_complex_list};

        let mut message = message::Builder::new_default();

        let mut test_complex_list = message.init_root::<test_complex_list::Builder<'_>>();

        {
            {
                let mut enum_list = test_complex_list.reborrow().init_enum_list(100);
                for i in 0..10 {
                    enum_list.set(i, AnEnum::Qux);
                }
                for i in 10..20 {
                    enum_list.set(i, AnEnum::Bar);
                }
            }

            {
                let mut text_list = test_complex_list.reborrow().init_text_list(2);
                text_list.set(0, "garply");
                text_list.set(1, "foo");
            }

            {
                let mut data_list = test_complex_list.reborrow().init_data_list(2);
                data_list.set(0, &[0u8, 1u8, 2u8]);
                data_list.set(1, &[255u8, 254u8, 253u8]);
            }

            {
                let mut prim_list_list = test_complex_list.reborrow().init_prim_list_list(2);
                {
                    prim_list_list.set(0, &[5, 6, 7]).unwrap();
                    assert_eq!(prim_list_list.reborrow().get(0).unwrap().len(), 3);
                }
                let mut prim_list = prim_list_list.init(1, 1);
                prim_list.set(0, -1);
            }

            {
                let mut prim_list_list_list =
                    test_complex_list.reborrow().init_prim_list_list_list(2);
                {
                    let mut prim_list_list = prim_list_list_list.reborrow().init(0, 2);
                    {
                        let mut prim_list = prim_list_list.reborrow().init(0, 2);
                        prim_list.set(0, 0);
                        prim_list.set(1, 1);
                    }
                    let mut prim_list = prim_list_list.init(1, 1);
                    prim_list.set(0, 255);
                }
                let prim_list_list = prim_list_list_list.init(1, 1);
                let mut prim_list = prim_list_list.init(0, 3);
                prim_list.set(0, 10);
                prim_list.set(1, 9);
                prim_list.set(2, 8);
            }

            {
                let mut enum_list_list = test_complex_list.reborrow().init_enum_list_list(2);
                {
                    let mut enum_list = enum_list_list.reborrow().init(0, 1);
                    enum_list.set(0, AnEnum::Bar);
                }
                let mut enum_list = enum_list_list.init(1, 2);
                enum_list.set(0, AnEnum::Foo);
                enum_list.set(1, AnEnum::Qux);
            }

            {
                let text_list_list = test_complex_list.reborrow().init_text_list_list(1);
                text_list_list.init(0, 1).set(0, "abc");
            }

            {
                let data_list_list = test_complex_list.reborrow().init_data_list_list(1);
                data_list_list.init(0, 1).set(0, &[255, 254, 253]);
            }

            {
                let struct_list_list = test_complex_list.reborrow().init_struct_list_list(1);
                struct_list_list.init(0, 1).get(0).set_int8_field(-1);
            }
        }

        let complex_list_reader = test_complex_list.into_reader();
        let enum_list_reader = complex_list_reader.get_enum_list().unwrap();
        for i in 0..10 {
            assert!(enum_list_reader.get(i) == Ok(AnEnum::Qux));
        }
        for i in 10..20 {
            assert!(enum_list_reader.get(i) == Ok(AnEnum::Bar));
        }

        let text_list = complex_list_reader.get_text_list().unwrap();
        assert_eq!(text_list.len(), 2);
        assert_eq!(text_list.get(0).unwrap(), "garply");
        assert_eq!(text_list.get(1).unwrap(), "foo");

        let data_list = complex_list_reader.get_data_list().unwrap();
        assert_eq!(data_list.len(), 2);
        assert!(data_list.get(0).unwrap() == [0u8, 1u8, 2u8]);
        assert!(data_list.get(1).unwrap() == [255u8, 254u8, 253u8]);

        let prim_list_list = complex_list_reader.get_prim_list_list().unwrap();
        assert_eq!(prim_list_list.len(), 2);
        assert_eq!(prim_list_list.get(0).unwrap().len(), 3);
        assert!(prim_list_list.get(0).unwrap().get(0) == 5);
        assert!(prim_list_list.get(0).unwrap().get(1) == 6);
        assert!(prim_list_list.get(0).unwrap().get(2) == 7);
        assert!(prim_list_list.get(1).unwrap().get(0) == -1);

        let prim_list_list_list = complex_list_reader.get_prim_list_list_list().unwrap();
        assert!(prim_list_list_list.get(0).unwrap().get(0).unwrap().get(0) == 0);
        assert!(prim_list_list_list.get(0).unwrap().get(0).unwrap().get(1) == 1);
        assert!(prim_list_list_list.get(0).unwrap().get(1).unwrap().get(0) == 255);
        assert!(prim_list_list_list.get(1).unwrap().get(0).unwrap().get(0) == 10);
        assert!(prim_list_list_list.get(1).unwrap().get(0).unwrap().get(1) == 9);
        assert!(prim_list_list_list.get(1).unwrap().get(0).unwrap().get(2) == 8);

        let enum_list_list = complex_list_reader.get_enum_list_list().unwrap();
        assert!(enum_list_list.get(0).unwrap().get(0) == Ok(AnEnum::Bar));
        assert!(enum_list_list.get(1).unwrap().get(0) == Ok(AnEnum::Foo));
        assert!(enum_list_list.get(1).unwrap().get(1) == Ok(AnEnum::Qux));

        assert_eq!(
            "abc",
            complex_list_reader
                .get_text_list_list()
                .unwrap()
                .get(0)
                .unwrap()
                .get(0)
                .unwrap()
        );
        assert!(
            complex_list_reader
                .get_data_list_list()
                .unwrap()
                .get(0)
                .unwrap()
                .get(0)
                .unwrap()
                == [255, 254, 253]
        );

        assert!(
            complex_list_reader
                .get_struct_list_list()
                .unwrap()
                .get(0)
                .unwrap()
                .get(0)
                .get_int8_field()
                == -1
        );
    }

    #[test]
    fn test_list_list_set_elem() {
        use crate::test_capnp::test_complex_list;

        let mut message1 = message::Builder::new_default();
        let mut message2 = message::Builder::new_default();

        let mut test_complex_list1 = message1.init_root::<test_complex_list::Builder<'_>>();
        let mut test_complex_list2 = message2.init_root::<test_complex_list::Builder<'_>>();

        {
            let mut prim_list_list1 = test_complex_list1.reborrow().init_prim_list_list(1);
            let mut prim_list_list2 = test_complex_list2.reborrow().init_prim_list_list(1);
            {
                let mut prim_list1 = prim_list_list1.reborrow().init(0, 3);
                prim_list1.set(0, 7);
                prim_list1.set(1, 8);
                prim_list1.set(2, 9);
                assert_eq!(prim_list1.len(), 3);

                prim_list_list2
                    .set(0, prim_list1.reborrow().into_reader())
                    .unwrap();

                let prim_list2 = prim_list_list2.get(0).unwrap();
                assert_eq!(prim_list2.len(), 3);
                assert_eq!(prim_list2.get(0), 7);
                assert_eq!(prim_list2.get(1), 8);
                assert_eq!(prim_list2.get(2), 9);
            }
        }
    }

    #[test]
    fn test_defaults() {
        use crate::test_capnp::{TestEnum, test_defaults};

        {
            let message = message::Builder::new_default();
            let test_defaults = message
                .get_root_as_reader::<test_defaults::Reader<'_>>()
                .expect("get_root_as_reader()");
            CheckTestMessage::check_test_message(test_defaults);
        }

        {
            let mut message = message::Builder::new_default();
            let test_defaults = message.init_root::<test_defaults::Builder<'_>>();
            CheckTestMessage::check_test_message(test_defaults);
        }

        {
            let mut message = message::Builder::new_default();
            let mut test_defaults = message
                .get_root::<test_defaults::Builder<'_>>()
                .expect("get_root()");
            test_defaults.set_bool_field(false);
            test_defaults.set_int8_field(63);
            test_defaults.set_int16_field(-1123);
            test_defaults.set_int32_field(445678);
            test_defaults.set_int64_field(-990123456789);
            test_defaults.set_u_int8_field(234);
            test_defaults.set_u_int16_field(56789);
            test_defaults.set_u_int32_field(123456789);
            test_defaults.set_u_int64_field(123456789012345);
            test_defaults.set_float32_field(7890.123);
            test_defaults.set_float64_field(5e55);
            test_defaults.set_enum_field(TestEnum::Baz);

            {
                let mut sub_builder = test_defaults.reborrow().get_struct_field().unwrap();
                sub_builder.set_text_field("garply");
            }

            assert_eq!(test_defaults.reborrow().get_bool_field(), false);
            assert_eq!(test_defaults.reborrow().get_int8_field(), 63);
            assert_eq!(test_defaults.reborrow().get_int16_field(), -1123);
            assert_eq!(test_defaults.reborrow().get_int32_field(), 445678);
            assert_eq!(test_defaults.reborrow().get_int64_field(), -990123456789);
            assert_eq!(test_defaults.reborrow().get_u_int8_field(), 234);
            assert_eq!(test_defaults.reborrow().get_u_int16_field(), 56789);
            assert_eq!(test_defaults.reborrow().get_u_int32_field(), 123456789);
            assert_eq!(
                test_defaults.reborrow().get_u_int64_field(),
                123456789012345
            );
            assert_eq!(test_defaults.reborrow().get_float32_field(), 7890.123);
            assert_eq!(test_defaults.reborrow().get_float64_field(), 5e55);
            assert_eq!(
                test_defaults.reborrow().get_enum_field().unwrap(),
                TestEnum::Baz
            );

            {
                let sub_builder = test_defaults.reborrow().get_struct_field().unwrap();
                assert_eq!("garply", sub_builder.get_text_field().unwrap());
            }
        }
    }

    #[test]
    fn test_default_initialization_multi_segment() {
        use crate::test_capnp::test_defaults;
        let builder_options = message::HeapAllocator::new()
            .first_segment_words(1)
            .allocation_strategy(::capnp::message::AllocationStrategy::FixedSize);
        let mut message = message::Builder::new(builder_options);
        let test_defaults = message.init_root::<test_defaults::Builder<'_>>();
        CheckTestMessage::check_test_message(test_defaults);
    }

    #[test]
    fn test_any_pointer() {
        use crate::test_capnp::{test_any_pointer, test_big_struct, test_empty_struct};

        let mut message = message::Builder::new_default();
        let mut test_any_pointer = message.init_root::<test_any_pointer::Builder<'_>>();

        test_any_pointer
            .reborrow()
            .init_any_pointer_field()
            .set_as("xyzzy")
            .unwrap();

        {
            let reader = test_any_pointer.reborrow().into_reader();
            assert_eq!(
                reader
                    .get_any_pointer_field()
                    .get_as::<::capnp::text::Reader<'_>>()
                    .unwrap(),
                "xyzzy"
            );
        }

        test_any_pointer
            .reborrow()
            .get_any_pointer_field()
            .init_as::<test_empty_struct::Builder<'_>>();
        test_any_pointer
            .reborrow()
            .get_any_pointer_field()
            .get_as::<test_empty_struct::Builder<'_>>()
            .unwrap();

        {
            let reader = test_any_pointer.reborrow().into_reader();
            reader
                .get_any_pointer_field()
                .get_as::<test_empty_struct::Reader<'_>>()
                .unwrap();
        }

        {
            let mut message = message::Builder::new_default();
            let mut test_big_struct = message.init_root::<test_big_struct::Builder<'_>>();
            test_big_struct.set_int32_field(-12345);
            test_any_pointer
                .get_any_pointer_field()
                .set_as(test_big_struct.reborrow().into_reader())
                .unwrap();
        }

        fn _test_lifetimes(body: test_big_struct::Reader<'_>) {
            let mut message = message::Builder::new_default();
            message.set_root(body).unwrap();
        }
    }

    #[test]
    fn test_writable_struct_pointer() {
        use crate::test_capnp::test_big_struct;

        let mut message = message::Builder::new_default();
        let mut big_struct = message.init_root::<test_big_struct::Builder<'_>>();

        let neg_seven: u64 = (-7i64) as u64;
        {
            let mut struct_field = big_struct.reborrow().init_struct_field();
            assert_eq!(struct_field.reborrow().get_uint64_field(), 0);

            struct_field.set_uint64_field(neg_seven);
            assert_eq!(struct_field.get_uint64_field(), neg_seven);
        }
        assert_eq!(
            big_struct
                .reborrow()
                .get_struct_field()
                .unwrap()
                .get_uint64_field(),
            neg_seven
        );
        {
            let mut struct_field = big_struct.reborrow().init_struct_field();
            assert_eq!(struct_field.reborrow().get_uint64_field(), 0);
            assert_eq!(struct_field.get_uint32_field(), 0);
        }

        {
            // getting before init is the same as init
            assert_eq!(
                big_struct
                    .reborrow()
                    .get_another_struct_field()
                    .unwrap()
                    .get_uint64_field(),
                0
            );
            big_struct
                .reborrow()
                .get_another_struct_field()
                .unwrap()
                .set_uint32_field(4294967265);

            // Alas, we need to make a copy to appease the reborrow checker.
            let mut other_message = message::Builder::new_default();
            other_message
                .set_root(
                    big_struct
                        .reborrow()
                        .get_another_struct_field()
                        .unwrap()
                        .into_reader(),
                )
                .unwrap();
            big_struct
                .set_struct_field(
                    other_message
                        .get_root::<test_big_struct::inner::Builder<'_>>()
                        .unwrap()
                        .into_reader(),
                )
                .unwrap();
        }

        assert_eq!(
            big_struct
                .reborrow()
                .get_struct_field()
                .unwrap()
                .get_uint32_field(),
            4294967265
        );
        {
            let mut other_struct_field = big_struct.reborrow().get_another_struct_field().unwrap();
            assert_eq!(other_struct_field.reborrow().get_uint32_field(), 4294967265);
            other_struct_field.set_uint32_field(42);
            assert_eq!(other_struct_field.get_uint32_field(), 42);
        }
        assert_eq!(
            big_struct
                .reborrow()
                .get_struct_field()
                .unwrap()
                .get_uint32_field(),
            4294967265
        );
        assert_eq!(
            big_struct
                .get_another_struct_field()
                .unwrap()
                .get_uint32_field(),
            42
        );
    }

    #[test]
    fn test_field_get_option() -> capnp::Result<()> {
        use crate::test_capnp::test_field_get_option as subject;

        let mut message_set = message::Builder::new_default();
        let mut message_unset = message::Builder::new_default();

        let mut test_set = message_set.init_root::<subject::Builder<'_>>();
        let mut test_unset = message_unset.init_root::<subject::Builder<'_>>();

        // Check setters

        test_set.set_text("foo");
        test_set.set_data(&[42]);
        {
            let mut b = test_set.reborrow().init_list(3);
            b.set(0, 1);
            b.set(1, 2);
            b.set(2, 3);
        }
        test_set.reborrow().init_empty_struct();
        test_set.reborrow().init_simple_struct().set_field("buzz");
        {
            let mut b = test_set.reborrow().init_any();
            b.set_as("dyn")?;
        }

        // Check builder getters

        assert_matches!(test_set.reborrow().get_text()?, Some(text::Builder { .. }));
        assert!(test_unset.reborrow().get_text()?.is_none());

        assert_matches!(test_set.reborrow().get_data()?, Some(&mut [..]));
        assert!(test_unset.reborrow().get_data()?.is_none());

        assert_matches!(
            test_set.reborrow().get_list()?,
            Some(primitive_list::Builder { .. })
        );
        assert!(test_unset.reborrow().get_list()?.is_none());

        assert_matches!(
            test_set.reborrow().get_empty_struct()?,
            Some(subject::empty_struct::Builder { .. })
        );
        assert!(test_unset.reborrow().get_empty_struct()?.is_none());

        assert_matches!(
            test_set.reborrow().get_simple_struct()?,
            Some(subject::simple_struct::Builder { .. })
        );
        assert!(test_unset.reborrow().get_simple_struct()?.is_none());

        // Check reader getters

        let set_reader = test_set.into_reader();
        let unset_reader = test_unset.into_reader();

        assert!(unset_reader.get_text()?.is_none());
        assert_eq!(set_reader.get_text()?, Some(capnp::text::Reader(b"foo")));

        assert!(unset_reader.get_data()?.is_none());
        assert_eq!(set_reader.get_data()?, Some(&[42][..]));

        assert!(unset_reader.get_list()?.is_none());
        let r = set_reader.get_list()?.expect("is some");
        assert_eq!(r.get(0), 1);
        assert_eq!(r.get(1), 2);
        assert_eq!(r.get(2), 3);

        assert!(unset_reader.get_empty_struct()?.is_none());
        assert!(set_reader.get_empty_struct()?.is_some());

        assert!(unset_reader.get_simple_struct()?.is_none());
        let r = set_reader.get_simple_struct()?.expect("is some");
        assert_eq!(r.get_field()?, Some(capnp::text::Reader(b"buzz")));

        assert!(unset_reader.get_any().is_none());
        assert!(set_reader.get_any().is_some());

        Ok(())
    }

    #[test]
    fn test_generic_one_parameter() {
        use crate::test_capnp::brand_once;

        let mut message_for_brand = message::Builder::new_default();
        let mut branded = message_for_brand.init_root::<brand_once::Builder<'_>>();
        {
            let branded_field = branded.reborrow().init_branded_field();
            let mut foo = branded_field.init_generic_field();
            foo.set_text_field("blah");
        }

        let reader = branded.into_reader();
        assert_eq!(
            "blah",
            reader
                .get_branded_field()
                .unwrap()
                .get_generic_field()
                .unwrap()
                .get_text_field()
                .unwrap()
        );
    }

    #[test]
    fn test_generic_two_parameter() {
        use crate::test_capnp::brand_twice;

        let mut message_for_brand = message::Builder::new_default();
        let mut branded = message_for_brand.init_root::<brand_twice::Builder<'_>>();
        {
            let mut baz = branded.reborrow().init_baz_field();
            baz.set_foo_field("blah").unwrap();
            let mut bar = baz.init_bar_field();
            bar.set_text_field("some text");
            bar.set_data_field(b"some data");
        }

        let reader = branded.into_reader();
        assert_eq!(
            "blah",
            reader.get_baz_field().unwrap().get_foo_field().unwrap()
        );
        assert_eq!(
            "some text",
            reader
                .get_baz_field()
                .unwrap()
                .get_bar_field()
                .unwrap()
                .get_text_field()
                .unwrap()
        );
        assert_eq!(
            b"some data",
            reader
                .get_baz_field()
                .unwrap()
                .get_bar_field()
                .unwrap()
                .get_data_field()
                .unwrap()
        );
    }

    #[test]
    fn test_generics() {
        use crate::test_capnp::{test_all_types, test_generics};
        use capnp::text;
        let mut message = message::Builder::new_default();
        let mut root: test_generics::Builder<'_, test_all_types::Owned, text::Owned> =
            message.init_root();
        init_test_message(root.reborrow().get_foo().unwrap());
        root.reborrow().set_bar("garply").unwrap();
        root.reborrow().get_dub().unwrap().set_foo("Hello").unwrap();
        {
            let mut bar: ::capnp::primitive_list::Builder<'_, u8> =
                root.reborrow().get_dub().unwrap().initn_bar(1);
            bar.set(0, 11);
        }
        {
            let mut rev_bar = root.reborrow().get_rev().unwrap().get_bar().unwrap();
            rev_bar.set_int8_field(111);
            let mut bool_list = rev_bar.init_bool_list(2);
            bool_list.set(0, false);
            bool_list.set(1, true);
        }

        CheckTestMessage::check_test_message(root.reborrow().get_foo().unwrap());
        let root_reader = root.into_reader();
        CheckTestMessage::check_test_message(root_reader.get_foo().unwrap());
        assert_eq!("garply", root_reader.get_bar().unwrap());
        let dub_reader = root_reader.get_dub().unwrap();
        assert_eq!("Hello", dub_reader.get_foo().unwrap());
        let bar_reader = dub_reader.get_bar().unwrap();
        assert_eq!(bar_reader.len(), 1);
        assert_eq!(bar_reader.get(0), 11);
    }

    // Checks that generated method `Params` and `Results` type aliases preserve
    // outer-to-inner generic parameter declaration order when filtering out
    // unused type parameters (e.g. `Qux` in `CallParams<Foo, Bar>`).
    #[test]
    fn test_generic_interface_params_order() {
        use crate::test_capnp::{test_all_types, test_generics};
        use capnp::{capability, data, text};

        struct DummyServer;

        impl test_generics::interface::Server<text::Owned, data::Owned, test_all_types::Owned>
            for DummyServer
        {
            async fn call(
                self: capability::Rc<Self>,
                _params: test_generics::interface::CallParams<text::Owned, data::Owned>,
                _results: test_generics::interface::CallResults<
                    text::Owned,
                    data::Owned,
                    test_all_types::Owned,
                >,
            ) -> Result<(), capnp::Error> {
                Ok(())
            }

            async fn other_call(
                self: capability::Rc<Self>,
                _params: test_generics::interface::OtherCallParams<text::Owned, data::Owned>,
                _results: test_generics::interface::OtherCallResults<text::Owned, data::Owned>,
            ) -> Result<(), capnp::Error> {
                Ok(())
            }
        }

        let _ = DummyServer;
    }

    #[test]
    fn test_generic_union() {
        use crate::test_capnp::{test_all_types, test_generics_union};
        use capnp::primitive_list;
        let mut message = message::Builder::new_default();
        {
            let mut root: test_generics_union::Builder<
                '_,
                test_all_types::Owned,
                primitive_list::Owned<u32>,
            > = message.init_root();
            {
                let mut bar = root.reborrow().initn_bar1(10);
                bar.set(5, 100);
            }
            assert!(!root.has_foo1());
            assert!(root.has_bar1());
            assert!(!root.has_foo2());

            match root.reborrow().which().unwrap() {
                test_generics_union::Bar1(Ok(bar)) => {
                    assert_eq!(bar.len(), 10);
                    assert_eq!(bar.get(0), 0);
                    assert_eq!(bar.get(5), 100);
                    assert_eq!(bar.get(9), 0);
                }
                _ => panic!("expected Bar1"),
            }

            {
                let mut foo = root.reborrow().init_foo2();
                foo.set_int32_field(37);
            }

            assert!(!root.has_foo1());
            assert!(!root.has_bar1());
            assert!(root.has_foo2());

            match root.reborrow().which().unwrap() {
                test_generics_union::Foo2(Ok(foo)) => {
                    assert_eq!(foo.get_int32_field(), 37);
                }
                _ => panic!("expected Foo2"),
            }
        }
    }

    #[test]
    fn test_generics_groups() {
        use crate::test_capnp::{test_all_types, test_generics_groups};
        use capnp::primitive_list;
        {
            let mut message = message::Builder::new_default();
            {
                let mut root: test_generics_groups::Builder<
                    '_,
                    test_all_types::Owned,
                    primitive_list::Owned<u32>,
                > = message.init_root();
                {
                    root.reborrow().get_foo().unwrap().set_int16_field(17);
                    let mut bar = root.init_bar();
                    let mut baz = bar.reborrow().initn_baz(5);
                    baz.set(2, 11);
                }
            }
            let root: test_generics_groups::Reader<
                '_,
                test_all_types::Owned,
                primitive_list::Owned<u32>,
            > = message.get_root_as_reader().unwrap();
            assert_eq!(17, root.get_foo().unwrap().get_int16_field());
            let baz = root.get_bar().get_baz().unwrap();
            assert_eq!(5, baz.len());
            assert_eq!(11, baz.get(2));
        }

        {
            let mut message = message::Builder::new_default();
            {
                let mut root: test_generics_groups::inner::Builder<
                    '_,
                    test_all_types::Owned,
                    primitive_list::Owned<u8>,
                    primitive_list::Owned<i16>,
                    primitive_list::Owned<u32>,
                > = message.init_root();
                {
                    let mut foo = root.reborrow().initn_foo(3);
                    foo.set(1, -1025);

                    let mut bar = root.get_bar();
                    bar.set_baz(());
                }
            }
            let root: test_generics_groups::inner::Reader<
                '_,
                test_all_types::Owned,
                primitive_list::Owned<u8>,
                primitive_list::Owned<i16>,
                primitive_list::Owned<u32>,
            > = message.get_root_as_reader().unwrap();
            let foo = root.get_foo().unwrap();
            assert_eq!(3, foo.len());
            assert_eq!(-1025, foo.get(1));
            match root.get_bar().which().unwrap() {
                test_generics_groups::inner::bar::Baz(()) => (),
                test_generics_groups::inner::bar::Qux(_) => panic!("expected baz"),
            }
        }
    }

    #[test]
    fn test_union() {
        use crate::test_capnp::test_union;

        let mut message = message::Builder::new_default();
        let mut union_struct = message.init_root::<test_union::Builder<'_>>();

        union_struct.reborrow().get_union0().set_u0f0s0(());
        match union_struct.reborrow().get_union0().which() {
            Ok(test_union::union0::U0f0s0(())) => {}
            _ => panic!(),
        }
        union_struct.reborrow().init_union0().set_u0f0s1(true);
        match union_struct.reborrow().get_union0().which() {
            Ok(test_union::union0::U0f0s1(true)) => {}
            _ => panic!(),
        }
        union_struct.reborrow().init_union0().set_u0f0s8(127);
        match union_struct.reborrow().get_union0().which() {
            Ok(test_union::union0::U0f0s8(127)) => {}
            _ => panic!(),
        }

        assert_eq!(union_struct.reborrow().get_union0().has_u0f0sp(), false);
        union_struct.reborrow().init_union0().set_u0f0sp("abcdef");
        assert_eq!(union_struct.get_union0().has_u0f0sp(), true);
    }

    #[test]
    fn test_union_defaults() {
        use crate::test_capnp::{test_union, test_union_defaults};

        {
            let message = message::Builder::new_default();
            let reader = message
                .get_root_as_reader::<test_union_defaults::Reader<'_>>()
                .expect("get_root_as_reader()");
            let field = reader.get_s16s8s64s8_set().unwrap();
            let test_union::union0::U0f0s16(_) = field.get_union0().which().unwrap() else {
                panic!("expected U0f0s16");
            };

            let test_union_defaults::inner1::A(17) = reader.get_inner1().which().unwrap() else {
                panic!("")
            };

            let test_union_defaults::inner2::C(Ok(capnp::text::Reader(b"grault"))) =
                reader.get_inner2().which().unwrap()
            else {
                panic!("")
            };
        }
    }

    #[test]
    fn test_constants() {
        use crate::test_capnp::{TestEnum, test_constants};
        assert_eq!(test_constants::BOOL_CONST, true);
        assert_eq!(test_constants::INT8_CONST, -123);
        assert_eq!(test_constants::INT16_CONST, -12345);
        assert_eq!(test_constants::INT32_CONST, -12345678);
        assert_eq!(test_constants::INT64_CONST, -123456789012345);
        assert_eq!(test_constants::UINT8_CONST, 234);
        assert_eq!(test_constants::UINT16_CONST, 45678);
        assert_eq!(test_constants::UINT32_CONST, 3456789012);
        assert_eq!(test_constants::UINT64_CONST, 12345678901234567890);
        assert_eq!(test_constants::FLOAT32_CONST, 1234.5);
        assert_eq!(test_constants::FLOAT64_CONST, -123e45);
        assert_eq!(test_constants::TEXT_CONST, "foo");
        assert_eq!(test_constants::COMPLEX_TEXT_CONST, "foo\"☺\'$$$");
        assert_eq!(test_constants::DATA_CONST, b"bar");
        {
            let struct_const_root = test_constants::STRUCT_CONST.get().unwrap();
            assert_eq!(struct_const_root.get_bool_field(), true);
            assert_eq!(struct_const_root.get_int8_field(), -12);
            assert_eq!(struct_const_root.get_int16_field(), 3456);
            assert_eq!(struct_const_root.get_int32_field(), -78901234);
            // ...
            assert_eq!(struct_const_root.get_text_field().unwrap(), "baz");
            assert_eq!(struct_const_root.get_data_field().unwrap(), b"qux");
            {
                let sub_reader = struct_const_root.get_struct_field().unwrap();
                assert_eq!(sub_reader.get_text_field().unwrap(), "nested");
                assert_eq!(
                    sub_reader
                        .get_struct_field()
                        .unwrap()
                        .get_text_field()
                        .unwrap(),
                    "really nested"
                );
            }
            // ...
        }

        assert!(test_constants::ENUM_CONST == TestEnum::Corge);

        let void_list = test_constants::VOID_LIST_CONST;
        assert_eq!(void_list.get().unwrap().len(), 6);

        let bool_list_const = test_constants::BOOL_LIST_CONST;
        let bool_list = bool_list_const.get().unwrap();
        assert_eq!(bool_list.len(), 4);
        assert_eq!(bool_list.get(0), true);
        assert_eq!(bool_list.get(1), false);
        assert_eq!(bool_list.get(2), false);
        assert_eq!(bool_list.get(3), true);

        let int8_list_const = test_constants::INT8_LIST_CONST;
        let int8_list = int8_list_const.get().unwrap();
        assert_eq!(int8_list.len(), 2);
        assert_eq!(int8_list.get(0), 111);
        assert_eq!(int8_list.get(1), -111);

        let int16_list_const = test_constants::INT16_LIST_CONST;
        let int16_list = int16_list_const.get().unwrap();
        assert_eq!(int16_list.len(), 2);
        assert_eq!(int16_list.get(0), 11111);
        assert_eq!(int16_list.get(1), -11111);

        let int32_list_const = test_constants::INT32_LIST_CONST;
        let int32_list = int32_list_const.get().unwrap();
        assert_eq!(int32_list.len(), 2);
        assert_eq!(int32_list.get(0), 111111111);
        assert_eq!(int32_list.get(1), -111111111);

        let int64_list_const = test_constants::INT64_LIST_CONST;
        let int64_list = int64_list_const.get().unwrap();
        assert_eq!(int64_list.len(), 2);
        assert_eq!(int64_list.get(0), 1111111111111111111);
        assert_eq!(int64_list.get(1), -1111111111111111111);

        let uint8_list_const = test_constants::UINT8_LIST_CONST;
        let uint8_list = uint8_list_const.get().unwrap();
        assert_eq!(uint8_list.len(), 2);
        assert_eq!(uint8_list.get(0), 111);
        assert_eq!(uint8_list.get(1), 222);

        let uint16_list_const = test_constants::UINT16_LIST_CONST;
        let uint16_list = uint16_list_const.get().unwrap();
        assert_eq!(uint16_list.len(), 2);
        assert_eq!(uint16_list.get(0), 33333);
        assert_eq!(uint16_list.get(1), 44444);

        // ...

        let text_list_const = test_constants::TEXT_LIST_CONST;
        let text_list = text_list_const.get().unwrap();
        assert_eq!(text_list.len(), 3);
        assert_eq!(text_list.get(0).unwrap(), "plugh");
        assert_eq!(text_list.get(1).unwrap(), "xyzzy");
        assert_eq!(text_list.get(2).unwrap(), "thud");

        let data_list_const = test_constants::DATA_LIST_CONST;
        let data_list = data_list_const.get().unwrap();
        assert_eq!(data_list.len(), 3);
        assert_eq!(data_list.get(0).unwrap(), b"oops");
        assert_eq!(data_list.get(1).unwrap(), b"exhausted");
        assert_eq!(data_list.get(2).unwrap(), b"rfc3092");

        let struct_list_const = test_constants::STRUCT_LIST_CONST;
        let struct_list = struct_list_const.get().unwrap();
        assert_eq!(struct_list.len(), 3);
        assert_eq!(struct_list.get(0).get_text_field().unwrap(), "structlist 1");
        assert_eq!(struct_list.get(1).get_text_field().unwrap(), "structlist 2");
        assert_eq!(struct_list.get(2).get_text_field().unwrap(), "structlist 3");
    }

    #[test]
    fn test_float_constants() {
        use crate::test_capnp::test_float_consts;

        assert!(test_float_consts::A.is_infinite());
        assert!(test_float_consts::A.is_sign_positive());

        assert!(test_float_consts::B.is_infinite());
        assert!(test_float_consts::B.is_sign_negative());

        assert!(test_float_consts::C.is_nan());

        assert!(test_float_consts::X.is_infinite());
        assert!(test_float_consts::X.is_sign_positive());

        assert!(test_float_consts::Y.is_infinite());
        assert!(test_float_consts::Y.is_sign_negative());

        assert!(test_float_consts::Z.is_nan());

        assert_eq!(test_float_consts::PI32, std::f32::consts::PI);
        assert_eq!(test_float_consts::PI64, std::f64::consts::PI);
    }

    #[test]
    fn test_set_root() {
        use crate::test_capnp::test_big_struct;

        let mut message1 = message::Builder::new_default();
        let mut message2 = message::Builder::new_default();
        let mut struct1 = message1.init_root::<test_big_struct::Builder<'_>>();
        struct1.set_uint8_field(3);
        message2.set_root(struct1.into_reader()).unwrap();
        let struct2 = message2.get_root::<test_big_struct::Builder<'_>>().unwrap();

        assert_eq!(struct2.get_uint8_field(), 3u8);
    }

    #[test]
    fn upgrade_struct() {
        use crate::test_capnp::{test_new_version, test_old_version};

        let mut message = message::Builder::new_default();
        {
            let mut old_version = message.init_root::<test_old_version::Builder<'_>>();
            old_version.set_old1(123);
            let mut names = old_version.init_old4(2);
            names.set(0, "alice");
            names.set(1, "bob");
        }
        {
            let new_version = message
                .get_root_as_reader::<test_new_version::Reader<'_>>()
                .unwrap();
            assert!(!new_version.has_new2());
            new_version.get_new2().unwrap();
            assert_eq!(
                new_version.reborrow().get_new3().unwrap().get_int8_field(),
                -123
            );

            let names = new_version.get_old4().unwrap();
            assert_eq!(names.len(), 2);
            assert_eq!(names.get(0).get_text_field().unwrap(), "alice");
            assert_eq!(names.get(1).get_text_field().unwrap(), "bob");
        }
        {
            let mut new_version = message.get_root::<test_new_version::Builder<'_>>().unwrap();
            assert!(!new_version.has_new2());
            new_version.reborrow().get_new2().unwrap();
            assert_eq!(
                new_version.reborrow().get_new3().unwrap().get_int8_field(),
                -123
            );

            let mut names = new_version.get_old4().unwrap();
            assert_eq!(names.len(), 2);
            assert_eq!(names.reborrow().get(0).get_text_field().unwrap(), "alice");
            assert_eq!(names.get(1).get_text_field().unwrap(), "bob");
        }
    }

    #[test]
    fn upgraded_struct_read_as_old() {
        use crate::test_capnp::{test_new_version, test_old_version};

        let mut message = message::Builder::new_default();
        {
            let mut new_version = message.init_root::<test_new_version::Builder<'_>>();
            new_version.set_old1(123);
            let mut names = new_version.init_old4(2);
            names.reborrow().get(0).set_text_field("alice");
            names.get(1).set_text_field("bob");
        }
        {
            let old_version = message
                .get_root_as_reader::<test_old_version::Reader<'_>>()
                .unwrap();
            assert_eq!(old_version.get_old1(), 123);
            let names = old_version.get_old4().unwrap();
            assert_eq!(names.len(), 2);
            assert_eq!(names.get(0).unwrap(), "alice");
            assert_eq!(names.get(1).unwrap(), "bob");
        }
        {
            let mut old_version = message.get_root::<test_old_version::Builder<'_>>().unwrap();
            assert_eq!(old_version.reborrow().get_old1(), 123);
            let mut names = old_version.get_old4().unwrap();
            assert_eq!(names.len(), 2);
            assert_eq!(names.reborrow().get(0).unwrap(), "alice");
            assert_eq!(names.reborrow().get(1).unwrap(), "bob");
        }
    }

    #[test]
    fn upgrade_union() {
        use crate::test_capnp::{test_new_union_version, test_old_union_version};
        // This tests for a specific case that was broken originally.
        let mut message = message::Builder::new_default();
        {
            let mut old_version = message.init_root::<test_old_union_version::Builder<'_>>();
            old_version.set_b(123);
        }

        {
            let new_version = message
                .get_root::<test_new_union_version::Builder<'_>>()
                .unwrap();
            match new_version.which().unwrap() {
                test_new_union_version::B(n) => assert_eq!(n, 123),
                _ => panic!("expected B"),
            }
        }
    }

    #[test]
    fn upgrade_list() {
        use crate::test_capnp::{test_any_pointer, test_lists};

        {
            let mut builder = message::Builder::new_default();
            let mut root = builder.init_root::<test_any_pointer::Builder<'_>>();
            {
                let mut list = root
                    .reborrow()
                    .get_any_pointer_field()
                    .initn_as::<::capnp::primitive_list::Builder<'_, u8>>(3);
                list.set(0, 12);
                list.set(1, 34);
                list.set(2, 56);
            }
            {
                let mut l = root
                    .get_any_pointer_field()
                    .get_as::<::capnp::struct_list::Builder<'_, test_lists::struct8::Owned>>()
                    .unwrap();
                assert_eq!(3, l.len());
                assert_eq!(12, l.reborrow().get(0).get_f());
                assert_eq!(34, l.reborrow().get(1).get_f());
                assert_eq!(56, l.reborrow().get(2).get_f());
            }
        }

        {
            let mut builder = message::Builder::new_default();
            let mut root = builder.init_root::<test_any_pointer::Builder<'_>>();
            {
                let mut list = root
                    .reborrow()
                    .get_any_pointer_field()
                    .initn_as::<::capnp::text_list::Builder<'_>>(3);
                list.set(0, "foo");
                list.set(1, "bar");
                list.set(2, "baz");
            }
            {
                let mut l = root
                    .get_any_pointer_field()
                    .get_as::<::capnp::struct_list::Builder<'_, test_lists::struct_p::Owned>>()
                    .unwrap();
                assert_eq!(3, l.len());
                assert_eq!("foo", l.reborrow().get(0).get_f().unwrap());
                assert_eq!("bar", l.reborrow().get(1).get_f().unwrap());
                assert_eq!("baz", l.reborrow().get(2).get_f().unwrap());
            }
        }
    }

    #[test]
    fn upgrade_struct_list() {
        use crate::test_capnp::{test_new_version, test_old_version};
        use capnp::struct_list;

        let segment0: &[capnp::Word] = &[
            capnp::word(1, 0, 0, 0, 0x1f, 0, 0, 0), // list, inline composite, 3 words
            capnp::word(4, 0, 0, 0, 1, 0, 2, 0), // struct tag. 1 element, 1 word data, 2 pointers.
            capnp::word(0xab, 0, 0, 0, 0, 0, 0, 0),
            capnp::word(0x05, 0, 0, 0, 0x42, 0, 0, 0), // list pointer, offset 1, type = BYTE, length 8.
            capnp::word(0, 0, 0, 0, 0, 0, 0, 0),
            capnp::word(0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x21, 0x21, 0), // "hello!!"
        ];

        let segment_array = &[capnp::Word::words_to_bytes(segment0)];
        let message_reader = message::Reader::new(
            message::SegmentArray::new(segment_array),
            ReaderOptions::new(),
        );

        let old_version: struct_list::Reader<'_, test_old_version::Owned> =
            message_reader.get_root().unwrap();
        assert_eq!(old_version.len(), 1);
        assert_eq!(old_version.get(0).get_old1(), 0xab);
        assert_eq!(old_version.get(0).get_old2().unwrap(), "hello!!");

        // Make the first segment exactly large enough to fit the original message.
        // This leaves no room for a far pointer landing pad in the first segment.
        let allocator = message::HeapAllocator::new().first_segment_words(6);

        let mut message = message::Builder::new(allocator);
        message.set_root(old_version).unwrap();
        {
            let segments = message.get_segments_for_output();
            assert_eq!(segments.len(), 1);
            assert_eq!(segments[0].len(), 6 * 8);
        }

        {
            let mut new_version: struct_list::Builder<'_, test_new_version::Owned> =
                message.get_root().unwrap();
            assert_eq!(new_version.len(), 1);
            assert_eq!(new_version.reborrow().get(0).get_old1(), 0xab);
            assert_eq!(new_version.reborrow().get(0).get_old2().unwrap(), "hello!!");
        }

        {
            let segments = message.get_segments_for_output();
            // Check the old list, including the tag, was zeroed.
            assert_eq!(&segments[0][8..40], &[0; 32][..]);
        }
    }

    #[test]
    fn upgrade_pointer_list() {
        use crate::test_capnp::test_any_pointer;

        let segment0_outer: &[capnp::Word] = &[
            capnp::word(0, 0, 0, 0, 0, 0, 0x1, 0),     // struct, 1 pointer
            capnp::word(0x1, 0, 0, 0, 0x27, 0, 0, 0),  // list. inline composite. 4 words.
            capnp::word(0x4, 0, 0, 0, 0x3, 0, 0x1, 0), // one element, 3 data words, 1 pointer.
            capnp::word(0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd), // data
            capnp::word(0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd), // data
            capnp::word(0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd), // data
            capnp::word(0, 0, 0, 0, 0, 0, 0, 0),       // null struct pointer
            // bad bytes that we don't want to escape
            capnp::word(0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb),
            capnp::word(0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb),
            // bug can cause this word to be read as the list element struct pointer
            capnp::word(0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00),
        ];

        let segment0 = &segment0_outer[..7]; // everything except the trailing 3 words

        {
            let mut message_builder = capnp::message::Builder::new_default();

            let segment_array = &[capnp::Word::words_to_bytes(segment0)];
            let message_reader = message::Reader::new(
                message::SegmentArray::new(segment_array),
                ReaderOptions::new(),
            );
            let root_reader: test_any_pointer::Reader<'_> = message_reader.get_root().unwrap();
            let list_reader: capnp::list_list::Reader<'_, capnp::primitive_list::Owned<i32>> =
                root_reader.get_any_pointer_field().get_as().unwrap();

            {
                let root_builder: test_any_pointer::Builder<'_> = message_builder.init_root();
                let mut any_builder = root_builder.get_any_pointer_field();
                any_builder.set_as(list_reader).unwrap();
            }
            let out_seg = message_builder.get_segments_for_output()[0];
            assert_eq!(out_seg, capnp::Word::words_to_bytes(segment0));
        }
    }

    #[test]
    fn all_types() {
        use crate::test_capnp::test_all_types;

        let mut message = message::Builder::new_default();
        init_test_message(message.init_root());
        let mut root = message.get_root::<test_all_types::Builder<'_>>().unwrap();
        CheckTestMessage::check_test_message(root.reborrow());
        CheckTestMessage::check_test_message(root.reborrow().into_reader());

        // Now force there to be multiple segments.
        let builder_options = message::HeapAllocator::new()
            .first_segment_words(1)
            .allocation_strategy(::capnp::message::AllocationStrategy::FixedSize);
        let mut message2 = message::Builder::new(builder_options);
        init_test_message(message2.init_root());
        let mut root2 = message2.get_root::<test_all_types::Builder<'_>>().unwrap();
        CheckTestMessage::check_test_message(root2.reborrow());
        CheckTestMessage::check_test_message(root2.reborrow().into_reader());

        // Far pointer overhead does not get counted in total_size().
        assert_eq!(root.total_size().unwrap(), root2.total_size().unwrap());
    }

    #[test]
    fn setters() {
        use crate::test_capnp::test_all_types;

        {
            let mut message = message::Builder::new_default();

            init_test_message(message.init_root::<test_all_types::Builder<'_>>());

            let mut message2 = message::Builder::new_default();
            let mut all_types2 = message2.init_root::<test_all_types::Builder<'_>>();

            all_types2
                .set_struct_field(
                    message
                        .get_root::<test_all_types::Builder<'_>>()
                        .unwrap()
                        .into_reader(),
                )
                .unwrap();
            CheckTestMessage::check_test_message(all_types2.reborrow().get_struct_field().unwrap());

            let reader = all_types2.into_reader().get_struct_field().unwrap();
            CheckTestMessage::check_test_message(reader);
        }

        {
            let builder_options = message::HeapAllocator::new()
                .first_segment_words(1)
                .allocation_strategy(::capnp::message::AllocationStrategy::FixedSize);
            let mut message = message::Builder::new(builder_options);

            init_test_message(message.init_root::<test_all_types::Builder<'_>>());

            let builder_options = message::HeapAllocator::new()
                .first_segment_words(1)
                .allocation_strategy(::capnp::message::AllocationStrategy::FixedSize);
            let mut message2 = message::Builder::new(builder_options);
            let mut all_types2 = message2.init_root::<test_all_types::Builder<'_>>();

            all_types2
                .set_struct_field(message.get_root_as_reader().unwrap())
                .unwrap();
            CheckTestMessage::check_test_message(all_types2.reborrow().get_struct_field().unwrap());

            let reader = all_types2.into_reader().get_struct_field().unwrap();
            CheckTestMessage::check_test_message(reader);
        }
    }

    /// https://github.com/capnproto/capnproto-rust/issues/525
    #[test]
    fn copy_nonoverlapping_null() {
        use crate::test_capnp::test_all_types;

        let mut message = message::Builder::new_default();
        let mut root: test_all_types::Builder<'_> = message.init_root();

        let mut message2 = message::Builder::new_default();
        let mut root2: test_all_types::Builder<'_> = message2.init_root();
        root2
            .set_data_list(root.reborrow().into_reader().get_data_list().unwrap())
            .unwrap();

        root2
            .set_struct_field(root.into_reader().get_struct_field().unwrap())
            .unwrap();
    }

    #[test]
    fn double_far_pointer() {
        let segment0: &[capnp::Word] = &[
            capnp::word(0, 0, 0, 0, 0, 0, 1, 0),
            // struct pointer, zero offset, zero data words, one pointer.
            capnp::word(6, 0, 0, 0, 1, 0, 0, 0),
            // far pointer, two-word landing pad, offset 0, segment 1.
        ];

        let segment1: &[capnp::Word] = &[
            capnp::word(2, 0, 0, 0, 2, 0, 0, 0),
            // landing pad start. offset 0, segment 2
            capnp::word(0, 0, 0, 0, 1, 0, 1, 0),
            // landing pad tag. struct pointer. One data word. One pointer.
        ];

        let segment2: &[capnp::Word] = &[
            capnp::word(0x1f, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f),
            // Data word.
            capnp::word(1, 0, 0, 0, 0x42, 0, 0, 0),
            // text pointer. offset zero. 1-byte elements. 8 total elements.
            capnp::word(b'h', b'e', b'l', b'l', b'o', b'.', b'\n', 0),
        ];

        let segment_array = &[
            capnp::Word::words_to_bytes(segment0),
            capnp::Word::words_to_bytes(segment1),
            capnp::Word::words_to_bytes(segment2),
        ];

        let message = message::Reader::new(
            message::SegmentArray::new(segment_array),
            ReaderOptions::new(),
        );

        let root: crate::test_capnp::test_any_pointer::Reader<'_> = message.get_root().unwrap();
        let s: crate::test_capnp::test_all_types::Reader<'_> =
            root.get_any_pointer_field().get_as().unwrap();
        assert_eq!(s.get_int8_field(), 0x1f);
        assert_eq!(s.get_int16_field(), 0x1f1f);
        assert_eq!(s.get_text_field().unwrap(), "hello.\n");
    }

    #[test]
    fn double_far_pointer_truncated_pad() {
        let segment0: &[capnp::Word] = &[
            capnp::word(6, 0, 0, 0, 1, 0, 0, 0),
            // far pointer, two-word landing pad, offset 0, segment 1.
        ];

        let segment1: &[capnp::Word] = &[
            capnp::word(2, 0, 0, 0, 2, 0, 0, 0),
            // landing pad start. offset 0, segment 2

            // For this message to be valid, there would need to be another word here.
        ];
        let segment2: &[capnp::Word] = &[capnp::word(0, 0, 0, 0, 0, 0, 0, 0)];

        let segment_array = &[
            capnp::Word::words_to_bytes(segment0),
            capnp::Word::words_to_bytes(segment1),
            capnp::Word::words_to_bytes(segment2),
        ];
        let message = message::Reader::new(
            message::SegmentArray::new(segment_array),
            ReaderOptions::new(),
        );

        match message.get_root::<crate::test_capnp::test_all_types::Reader<'_>>() {
            Ok(_) => panic!("expected out-of-bounds error"),
            Err(e) => {
                assert_eq!(&e.to_string(), "Message contains out-of-bounds pointer")
            }
        }
    }

    #[test]
    fn double_far_pointer_out_of_bounds() {
        let segment0: &[capnp::Word] = &[
            capnp::word(6, 0, 0, 0, 1, 0, 0, 0),
            // far pointer, two-word landing pad, offset 0, segment 1.
        ];

        let segment1: &[capnp::Word] = &[
            capnp::word(0xa, 0, 0, 0, 2, 0, 0, 0),
            // landing pad start. offset 1, segment 2
            capnp::word(0, 0, 0, 0, 1, 0, 1, 0),
            // landing pad tag. struct pointer. One data word. One pointer.
        ];
        let segment2: &[capnp::Word] = &[capnp::word(0, 0, 0, 0, 0, 0, 0, 0)];

        let segment_array = &[
            capnp::Word::words_to_bytes(segment0),
            capnp::Word::words_to_bytes(segment1),
            capnp::Word::words_to_bytes(segment2),
        ];
        let message = message::Reader::new(
            message::SegmentArray::new(segment_array),
            ReaderOptions::new(),
        );

        match message.get_root::<crate::test_capnp::test_all_types::Reader<'_>>() {
            Ok(_) => panic!("expected out-of-bounds error"),
            Err(e) => {
                assert_eq!(e.to_string(), "Message contains out-of-bounds pointer")
            }
        }
    }

    #[test]
    fn far_pointer_pointing_at_self() {
        use crate::test_capnp::test_all_types;

        let words: &[capnp::Word] = &[
            capnp::word(0, 0, 0, 0, 0, 0, 1, 0), // struct, one pointer
            capnp::word(0xa, 0, 0, 0, 0, 0, 0, 0),
        ]; // far pointer, points to self
        let segment_array = &[capnp::Word::words_to_bytes(words)];

        let message_reader = message::Reader::new(
            message::SegmentArray::new(segment_array),
            ReaderOptions::new(),
        );

        let reader = message_reader
            .get_root::<test_all_types::Reader<'_>>()
            .unwrap();
        assert!(reader.total_size().is_err());
        let mut builder = ::capnp::message::Builder::new_default();
        assert!(builder.set_root(reader).is_err());
    }

    #[test]
    fn text_builder_int_underflow() {
        use crate::test_capnp::test_any_pointer;

        let mut message = message::Builder::new_default();
        {
            let mut root = message.init_root::<test_any_pointer::Builder<'_>>();
            let _: ::capnp::data::Builder<'_> = root.reborrow().get_any_pointer_field().initn_as(0);

            // No NUL terminator!
            let result = root
                .get_any_pointer_field()
                .get_as::<::capnp::text::Builder<'_>>();
            assert!(result.is_err());
        }
    }

    #[test]
    fn inline_composite_list_int_overflow() {
        let words: &[capnp::Word] = &[
            capnp::word(0, 0, 0, 0, 0, 0, 1, 0),
            capnp::word(1, 0, 0, 0, 0x17, 0, 0, 0),
            capnp::word(0, 0, 0, 128, 16, 0, 0, 0),
            capnp::word(0, 0, 0, 0, 0, 0, 0, 0),
            capnp::word(0, 0, 0, 0, 0, 0, 0, 0),
        ];
        let segment_array = &[capnp::Word::words_to_bytes(words)];

        let message = message::Reader::new(
            message::SegmentArray::new(segment_array),
            ReaderOptions::new(),
        );

        let root: crate::test_capnp::test_any_pointer::Reader<'_> = message.get_root().unwrap();
        match root.total_size() {
            Err(e) => assert_eq!(
                "InlineComposite list's elements overrun its word count.",
                &e.to_string()
            ),
            _ => panic!("did not get expected error"),
        }

        {
            let result = root.get_any_pointer_field()
                .get_as::<::capnp::struct_list::Reader<'_,crate::test_capnp::test_all_types::Owned>>();

            assert!(result.is_err());
        }

        let mut message_builder = message::Builder::new_default();
        let builder_root =
            message_builder.init_root::<crate::test_capnp::test_any_pointer::Builder<'_>>();
        match builder_root.get_any_pointer_field().set_as(root) {
            Err(e) => assert_eq!(
                "InlineComposite list's elements overrun its word count.",
                &e.to_string()
            ),
            _ => panic!("did not get expected error"),
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn long_u64_list() {
        use crate::test_capnp::test_all_types;

        let length: u32 = 1 << 27;
        let step_exponent = 18;

        let mut message = message::Builder::new_default();
        {
            let root: test_all_types::Builder<'_> = message.init_root();
            let mut list = root.init_u_int64_list(length);
            for ii in 0..(length >> step_exponent) {
                let jj = ii << step_exponent;
                list.set(jj, jj as u64);
            }
            for ii in 0..(length >> step_exponent) {
                let jj = ii << step_exponent;
                assert_eq!(list.get(jj), jj as u64);
            }
        }

        let mut message2 = message::Builder::new_default();
        {
            let root: test_all_types::Reader<'_> = message.get_root_as_reader().unwrap();
            let mut root2: test_all_types::Builder<'_> = message2.init_root();

            let list = root.get_u_int64_list().unwrap();

            root2.set_u_int64_list(list).unwrap();
            let list2 = root2.get_u_int64_list().unwrap();

            for ii in 0..(length >> step_exponent) {
                let jj = ii << step_exponent;
                assert_eq!(list.get(jj), jj as u64);
                assert_eq!(list2.get(jj), jj as u64);
            }
        }

        // Clear the message. (At one point this failed with an integer overflow.)
        message.init_root::<test_all_types::Builder<'_>>();
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn long_struct_list() {
        use crate::test_capnp::test_lists;

        let length: u32 = 1 << 27;
        let step_exponent = 18;

        let mut message = message::Builder::new_default();
        {
            let root: test_lists::Builder<'_> = message.init_root();
            let mut list = root.init_list64(length);
            for ii in 0..(length >> step_exponent) {
                let jj = ii << step_exponent;
                list.reborrow().get(jj).set_f(jj as u64);
            }
            for ii in 0..(length >> step_exponent) {
                let jj = ii << step_exponent;
                assert_eq!(list.reborrow().get(jj).get_f(), jj as u64);
            }
        }

        let root: test_lists::Reader<'_> = message.get_root_as_reader().unwrap();
        let list = root.get_list64().unwrap();
        for ii in 0..(length >> step_exponent) {
            let jj = ii << step_exponent;
            assert_eq!(list.get(jj).get_f(), jj as u64);
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn long_list_list() {
        use crate::test_capnp::test_lists;

        let length: u32 = 1 << 27;
        let step_exponent = 18;

        let mut message = message::Builder::new_default();
        {
            let root: test_lists::Builder<'_> = message.init_root();
            let mut list = root.init_int32_list_list(length);
            for ii in 0..(length >> step_exponent) {
                let jj = ii << step_exponent;
                list.reborrow().init(jj, 1).set(0, jj as i32);
            }
            for ii in 0..(length >> step_exponent) {
                let jj = ii << step_exponent;
                let elem = list.reborrow().get(jj).unwrap();
                assert_eq!(elem.len(), 1);
                assert_eq!(elem.get(0), jj as i32);
            }
        }

        let root: test_lists::Reader<'_> = message.get_root_as_reader().unwrap();
        let list = root.get_int32_list_list().unwrap();
        for ii in 0..(length >> step_exponent) {
            let jj = ii << step_exponent;
            let elem = list.get(jj).unwrap();
            assert_eq!(elem.len(), 1);
            assert_eq!(elem.get(0), jj as i32);
        }
    }

    #[test]
    fn traversal_limit_exceeded() {
        use crate::test_capnp::test_all_types;

        let mut message = message::Builder::new_default();
        init_test_message(message.init_root());

        let segments = message.get_segments_for_output();
        let reader = message::Reader::new(
            message::SegmentArray::new(&segments),
            *ReaderOptions::new().traversal_limit_in_words(Some(2)),
        );
        match reader.get_root::<test_all_types::Reader<'_>>() {
            Err(e) => assert_eq!(&e.to_string(), "Read limit exceeded"),
            Ok(_) => panic!("expected error"),
        }
    }

    #[test]
    fn void_list_amplification() {
        use crate::test_capnp::{test_all_types, test_any_pointer};

        let mut message = message::Builder::new_default();
        {
            let root = message.init_root::<test_any_pointer::Builder<'_>>();
            let _: ::capnp::primitive_list::Builder<'_, ()> =
                root.get_any_pointer_field().initn_as((1 << 29) - 1);
        }
        let segments = message.get_segments_for_output();
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].len(), 16); // 2 words

        let reader =
            message::Reader::new(message::SegmentArray::new(&segments), ReaderOptions::new());
        let root = reader.get_root::<test_any_pointer::Reader<'_>>().unwrap();
        let result = root
            .get_any_pointer_field()
            .get_as::<::capnp::struct_list::Reader<'_, test_all_types::Owned>>();
        assert!(result.is_err());
    }

    #[test]
    fn empty_struct_list_amplification() {
        use crate::test_capnp::{test_all_types, test_any_pointer, test_empty_struct};

        let mut message = message::Builder::new_default();
        {
            let root = message.init_root::<test_any_pointer::Builder<'_>>();
            let _: ::capnp::struct_list::Builder<'_, test_empty_struct::Owned> =
                root.get_any_pointer_field().initn_as((1 << 29) - 1);
        }
        {
            let segments = message.get_segments_for_output();
            assert_eq!(segments.len(), 1);
            assert_eq!(segments[0].len(), 3 * 8); // 3 words

            let reader =
                message::Reader::new(message::SegmentArray::new(&segments), ReaderOptions::new());
            let root = reader.get_root::<test_any_pointer::Reader<'_>>().unwrap();
            let result = root
                .get_any_pointer_field()
                .get_as::<::capnp::struct_list::Reader<'_, test_all_types::Owned>>();
            assert!(result.is_err());
        }

        // At one point this took a long time because zero_object_helper() would iterate through
        // the whole list, even though its elements were void.
        message.init_root::<test_any_pointer::Builder<'_>>();
    }

    #[test]
    fn total_size_struct_list_amplification() {
        use crate::test_capnp::test_any_pointer;

        let words: &[capnp::Word] = &[
            capnp::word(0, 0, 0, 0, 0, 0, 1, 0),   // struct, one pointers
            capnp::word(1, 0, 0, 0, 0xf, 0, 0, 0), // list, inline composite, one word
            capnp::word(0, 0x80, 0xc2, 0xff, 0, 0, 0, 0), // large struct, but zero of them
            capnp::word(0, 0, 0x20, 0, 0, 0, 0x22, 0),
        ];
        let segment_array = &[capnp::Word::words_to_bytes(words)];

        let message_reader = message::Reader::new(
            message::SegmentArray::new(segment_array),
            ReaderOptions::new(),
        );

        let reader = message_reader
            .get_root::<test_any_pointer::Reader<'_>>()
            .unwrap();
        reader.total_size().unwrap();

        let mut builder = ::capnp::message::Builder::new_default();
        assert!(builder.set_root(reader).is_err()); // read limit exceeded
    }

    #[test]
    fn null_struct_fields() {
        use crate::test_capnp::test_all_types;
        let mut message = message::Builder::new_default();
        {
            let mut test = message.init_root::<test_all_types::Builder<'_>>();
            test.set_text_field("Hello");
        }
        let reader = message
            .get_root::<test_all_types::Builder<'_>>()
            .unwrap()
            .into_reader();
        assert_eq!(reader.get_text_field().unwrap(), "Hello");
        assert_eq!(reader.has_struct_field(), false);
        let nested = reader.get_struct_field().unwrap();
        assert_eq!(nested.get_int8_field(), 0);
        assert_eq!(nested.get_u_int64_field(), 0);
        assert_eq!(nested.get_void_list().unwrap().len(), 0);
        assert_eq!(nested.get_float64_list().unwrap().len(), 0);
        assert_eq!(nested.get_struct_list().unwrap().len(), 0);
        assert_eq!(nested.get_text_field().unwrap(), "");
        let empty_slice: &[u8] = &[];
        assert_eq!(nested.get_data_field().unwrap(), empty_slice);
    }

    // At one point this failed to typecheck, giving the error:
    // "no method named `get_any_pointer_field` found for type `test_capnp::test_any_pointer::Pipeline`"
    #[allow(unused)]
    fn pipeline_any_pointer(foo: crate::test_capnp::test_any_pointer::Pipeline) {
        let _ = foo.get_any_pointer_field();
    }

    #[test]
    fn set_with_caveats() {
        use crate::test_capnp::test_all_types;
        let mut message = message::Builder::new_default();
        let root: test_all_types::Builder<'_> = message.init_root();
        let mut list = root.init_struct_list(2);
        {
            let mut message1 = message::Builder::new_default();
            let mut root1: test_all_types::Builder<'_> = message1.init_root();
            root1.set_int8_field(11);
            list.set_with_caveats(0, root1.into_reader()).unwrap();
        }
        {
            let mut message2 = message::Builder::new_default();
            let mut root2: test_all_types::Builder<'_> = message2.init_root();
            init_test_message(root2.reborrow());
            list.set_with_caveats(1, root2.into_reader()).unwrap();
        }

        let list_reader = list.into_reader();
        assert_eq!(11, list_reader.get(0).get_int8_field());
        CheckTestMessage::check_test_message(list_reader.get(1));
    }

    #[test]
    fn get_raw_struct_data() {
        use crate::test_capnp::test_all_types;
        use capnp::traits::HasStructSize;
        let mut message = message::Builder::new_default();
        let mut root: test_all_types::Builder<'_> = message.init_root();
        root.set_int8_field(3);
        root.set_int16_field(0x0abb);
        let struct_size = <test_all_types::Builder<'_> as HasStructSize>::STRUCT_SIZE;
        {
            let raw_bytes = ::capnp::raw::get_struct_data_section(root.reborrow().into_reader());
            assert_eq!(raw_bytes.len(), (struct_size.data * 8) as usize);
            assert_eq!(raw_bytes[0], 0); // boolField
            assert_eq!(raw_bytes[1], 3); // int8Field
            assert_eq!(raw_bytes[2], 0xbb); // int16Field less significant byte
            assert_eq!(raw_bytes[3], 0x0a); // int16Field more significant byte
        }
    }

    #[test]
    fn get_raw_list_data() {
        use crate::test_capnp::test_all_types;
        let mut message = message::Builder::new_default();
        let mut root: test_all_types::Builder<'_> = message.init_root();
        {
            let mut uint16_list = root.reborrow().init_u_int16_list(5);
            uint16_list.set(0, 10);
            uint16_list.set(1, 11);
            uint16_list.set(2, 12);
            uint16_list.set(3, 13);
            uint16_list.set(4, 14);
            assert_eq!(
                ::capnp::raw::get_list_element_size(uint16_list.reborrow().into_reader()),
                ::capnp::private::layout::ElementSize::TwoBytes
            );

            assert_eq!(
                ::capnp::raw::get_list_step_size_in_bits(uint16_list.reborrow().into_reader()),
                16
            );

            assert_eq!(
                ::capnp::raw::get_list_bytes(uint16_list.reborrow().into_reader()),
                &[10, 0, 11, 0, 12, 0, 13, 0, 14, 0]
            );
        }
    }

    #[test]
    fn get_struct_pointer_section() {
        use crate::test_capnp::test_all_types;
        let mut message = message::Builder::new_default();
        let mut root: test_all_types::Builder<'_> = message.init_root();
        init_test_message(root.reborrow().init_struct_field());
        let pointers = ::capnp::raw::get_struct_pointer_section(root.into_reader());
        let substruct: test_all_types::Reader<'_> = pointers.get(2).get_as().unwrap();
        CheckTestMessage::check_test_message(substruct);
    }

    #[test]
    fn struct_list_iterator() {
        use crate::test_capnp::test_all_types;
        let mut message = message::Builder::new_default();
        {
            let root: test_all_types::Builder<'_> = message.init_root();
            let mut struct_list = root.init_struct_list(6);
            let mut t0 = struct_list.reborrow().get(0);
            t0.set_u_int32_field(0);

            let mut t1 = struct_list.reborrow().get(1);
            t1.set_u_int32_field(1);

            let mut t2 = struct_list.reborrow().get(2);
            t2.set_u_int32_field(2);

            let mut t3 = struct_list.reborrow().get(3);
            t3.set_u_int32_field(3);

            let mut t4 = struct_list.reborrow().get(4);
            t4.set_u_int32_field(4);

            let mut t5 = struct_list.reborrow().get(5);
            t5.set_u_int32_field(5);
        }

        let reader = message
            .get_root_as_reader::<test_all_types::Reader<'_>>()
            .unwrap();
        let structs = reader.get_struct_list().unwrap();

        let mut iter = structs.iter();
        assert_eq!(3, iter.nth(3).unwrap().get_u_int32_field());
        assert_eq!(4, iter.next().unwrap().get_u_int32_field());
        assert_eq!(5, iter.next().unwrap().get_u_int32_field());

        let mut c = 2;
        for s in structs.iter().skip(2) {
            assert_eq!(c, s.get_u_int32_field());
            c += 1;
        }

        {
            assert_eq!(structs.len(), 6);
            let mut overflow_iter = structs.iter();
            assert_eq!(overflow_iter.size_hint(), (6, Some(6)));
            assert!(overflow_iter.nth(4).is_some());

            // `nth` is zero-indexed, so the first five elements have been consumed.
            // One element remains.
            assert_eq!(overflow_iter.size_hint(), (1, Some(1)));

            // Taking the second element now fails. (Zero indexing means "second" = `nth(1)`).
            assert!(overflow_iter.nth(1).is_none());

            // The previous call pushed us to the end, even though it returned None.
            assert!(overflow_iter.next().is_none());
        }
    }

    #[test]
    fn name_annotation() {
        use crate::test_capnp::renamed_struct;
        let mut message = message::Builder::new_default();
        {
            let mut root: renamed_struct::Builder<'_> = message.init_root();
            root.set_good_field_name(true);
            root.set_another_good_field_name(renamed_struct::RenamedEnum::Bar);

            let renamed_union = root.get_renamed_union();
            renamed_union.init_qux();
        }
        {
            let root: renamed_struct::Reader<'_> = message.get_root_as_reader().unwrap();
            match root.which().unwrap() {
                renamed_struct::GoodFieldName(true) => (),
                _ => panic!("expected GoodFieldName(true)"),
            }
            assert!(
                renamed_struct::RenamedEnum::Bar == root.get_another_good_field_name().unwrap()
            );

            match root.get_renamed_union().which().unwrap() {
                renamed_struct::renamed_union::Qux(_) => (),
                _ => panic!("expected Qux"),
            }
        }
    }

    #[test]
    fn test_typed_builder_reader() {
        use crate::test_capnp::test_all_types;

        let mut typed_builder = TypedBuilder::<test_all_types::Owned>::new_default();
        init_test_message(typed_builder.init_root());

        CheckTestMessage::check_test_message(typed_builder.get_root().unwrap());
        CheckTestMessage::check_test_message(typed_builder.get_root_as_reader().unwrap());

        let mut buffer = vec![];
        capnp::serialize_packed::write_message(&mut buffer, typed_builder.borrow_inner()).unwrap();

        let reader =
            capnp::serialize_packed::read_message(buffer.as_slice(), ReaderOptions::new()).unwrap();
        let message_reader = TypedReader::<_, test_all_types::Owned>::new(reader);
        CheckTestMessage::check_test_message(message_reader.get().unwrap());
    }

    #[test]
    fn test_slice_segments() {
        use crate::test_capnp::test_all_types;

        let mut typed_builder = TypedBuilder::<test_all_types::Owned>::new_default();
        init_test_message(typed_builder.init_root());

        CheckTestMessage::check_test_message(typed_builder.get_root().unwrap());
        CheckTestMessage::check_test_message(typed_builder.get_root_as_reader().unwrap());

        let mut buffer = Word::allocate_zeroed_vec(512);

        capnp::serialize::write_message(
            Word::words_to_bytes_mut(&mut buffer),
            typed_builder.borrow_inner(),
        )
        .unwrap();

        let reader = capnp::serialize::read_message_from_flat_slice(
            &mut Word::words_to_bytes(&buffer),
            ReaderOptions::new(),
        )
        .unwrap();
        let message_reader = TypedReader::<_, test_all_types::Owned>::new(reader);
        CheckTestMessage::check_test_message(message_reader.get().unwrap());
    }

    #[test]
    fn test_no_alloc_slice_segments() {
        use crate::test_capnp::test_all_types;

        let mut typed_builder = TypedBuilder::<test_all_types::Owned>::new_default();
        init_test_message(typed_builder.init_root());

        CheckTestMessage::check_test_message(typed_builder.get_root().unwrap());
        CheckTestMessage::check_test_message(typed_builder.get_root_as_reader().unwrap());

        let mut buffer = Word::allocate_zeroed_vec(512);

        capnp::serialize::write_message(
            Word::words_to_bytes_mut(&mut buffer),
            typed_builder.borrow_inner(),
        )
        .unwrap();

        let reader = capnp::serialize::read_message_from_flat_slice_no_alloc(
            &mut Word::words_to_bytes(&buffer),
            ReaderOptions::new(),
        )
        .unwrap();
        let message_reader = TypedReader::<_, test_all_types::Owned>::new(reader);
        CheckTestMessage::check_test_message(message_reader.get().unwrap());
    }

    #[test]
    fn test_read_message_no_alloc() {
        use crate::test_capnp::test_all_types;

        let mut typed_builder = TypedBuilder::<test_all_types::Owned>::new_default();
        init_test_message(typed_builder.init_root());

        CheckTestMessage::check_test_message(typed_builder.get_root().unwrap());
        CheckTestMessage::check_test_message(typed_builder.get_root_as_reader().unwrap());

        let mut buffer = Word::allocate_zeroed_vec(512);

        capnp::serialize::write_message(
            Word::words_to_bytes_mut(&mut buffer),
            typed_builder.borrow_inner(),
        )
        .unwrap();

        let mut read_buffer = Word::allocate_zeroed_vec(512);
        let reader = capnp::serialize::read_message_no_alloc(
            &mut Word::words_to_bytes(&buffer),
            Word::words_to_bytes_mut(&mut read_buffer),
            ReaderOptions::new(),
        )
        .unwrap();
        let message_reader = TypedReader::<_, test_all_types::Owned>::new(reader);
        CheckTestMessage::check_test_message(message_reader.get().unwrap());
    }

    #[test]
    fn test_read_message_no_alloc_multi_segment() {
        use crate::test_capnp::test_all_types;

        let builder_options = message::HeapAllocator::new()
            .first_segment_words(1)
            .allocation_strategy(::capnp::message::AllocationStrategy::FixedSize);
        let mut typed_builder =
            TypedBuilder::<test_all_types::Owned>::new(message::Builder::new(builder_options));
        init_test_message(typed_builder.init_root());

        CheckTestMessage::check_test_message(typed_builder.get_root().unwrap());
        CheckTestMessage::check_test_message(typed_builder.get_root_as_reader().unwrap());

        let mut buffer = Word::allocate_zeroed_vec(512);

        capnp::serialize::write_message(
            Word::words_to_bytes_mut(&mut buffer),
            typed_builder.borrow_inner(),
        )
        .unwrap();

        let mut read_buffer = Word::allocate_zeroed_vec(512);
        let reader = capnp::serialize::read_message_no_alloc(
            &mut Word::words_to_bytes(&buffer),
            Word::words_to_bytes_mut(&mut read_buffer),
            ReaderOptions::new(),
        )
        .unwrap();
        let message_reader = TypedReader::<_, test_all_types::Owned>::new(reader);
        CheckTestMessage::check_test_message(message_reader.get().unwrap());
    }

    #[cfg_attr(miri, ignore)]
    #[test]
    fn test_raw_code_generator_request_path() {
        use capnp::serialize;
        use std::fs;

        let raw_code_gen_request = fs::read(concat!(env!("OUT_DIR"), "/raw_code_gen_request.bin"))
            .expect("Failed to open raw code gen request file");

        let reader =
            serialize::read_message(raw_code_gen_request.as_slice(), ReaderOptions::new()).unwrap();
        let generator_context = capnpc::codegen::GeneratorContext::new(&reader).unwrap();
        assert!(!generator_context.node_map.is_empty());
        assert!(!generator_context.scope_map.is_empty());
    }

    // At one point, the lifetimes in the generated code made the following function
    // fail to typecheck.
    #[allow(unused)]
    fn set_struct_list<'a, 'b>(
        mut b: crate::test_capnp::test_all_types::Builder<'a>,
        r: crate::test_capnp::test_all_types::Reader<'b>,
    ) -> ::capnp::Result<()> {
        b.set_struct_list(r.get_struct_list()?)
    }

    #[test]
    fn different_brands_of_structs_compare_differently() -> capnp::Result<()> {
        use crate::test_capnp::test_generics;
        use capnp::introspect::Introspect;
        let schema_t_t = {
            let capnp::introspect::TypeVariant::Struct(schema) =
                test_generics::Owned::<capnp::text::Owned, capnp::text::Owned>::introspect()
                    .which()
            else {
                panic!("expected struct")
            };
            capnp::schema::StructSchema::new(schema)
        };
        let schema_d_d = {
            let capnp::introspect::TypeVariant::Struct(schema) =
                test_generics::Owned::<capnp::data::Owned, capnp::data::Owned>::introspect()
                    .which()
            else {
                panic!("expected struct")
            };
            capnp::schema::StructSchema::new(schema)
        };

        assert_ne!(schema_t_t, schema_d_d);

        let foo_t_t = schema_t_t.get_field_by_name("foo")?;
        let foo_d_d = schema_d_d.get_field_by_name("foo")?;

        assert_ne!(foo_t_t, foo_d_d);

        Ok(())
    }

    #[test]
    fn types_compare_in_sane_ways() -> capnp::Result<()> {
        use capnp::introspect::Introspect;
        let all_types = {
            let capnp::introspect::TypeVariant::Struct(all_types) =
                crate::test_capnp::test_all_types::Owned::introspect().which()
            else {
                panic!("expected struct")
            };
            capnp::schema::StructSchema::new(all_types)
        };

        let all_defaults = {
            let capnp::introspect::TypeVariant::Struct(all_defaults) =
                crate::test_capnp::test_defaults::Owned::introspect().which()
            else {
                panic!("expected struct")
            };
            capnp::schema::StructSchema::new(all_defaults)
        };

        assert_eq!(
            all_types.get_field_by_name("int8Field")?.get_type(),
            all_types.get_field_by_name("int8Field")?.get_type()
        );
        assert_ne!(
            all_types.get_field_by_name("int8Field")?.get_type(),
            all_types.get_field_by_name("int64Field")?.get_type()
        );
        assert_eq!(
            all_types.get_field_by_name("dataField")?.get_type(),
            all_defaults.get_field_by_name("dataField")?.get_type()
        );
        assert_ne!(
            all_types.get_field_by_name("dataField")?.get_type(),
            all_defaults.get_field_by_name("dataList")?.get_type()
        );
        assert_eq!(
            all_types.get_field_by_name("structField")?.get_type(),
            all_defaults.get_field_by_name("structField")?.get_type()
        );

        let capnp::introspect::TypeVariant::List(list_member) =
            all_types.get_field_by_name("textList")?.get_type().which()
        else {
            panic!("expected list")
        };
        assert_eq!(
            list_member,
            all_types.get_field_by_name("textField")?.get_type()
        );
        assert_ne!(
            list_member,
            all_types.get_field_by_name("dataField")?.get_type()
        );

        Ok(())
    }

    #[test]
    fn newtype_group_traits_round_trip() {
        use crate::test_newtype_capnp::{shapes, vec3};

        // Generic over any Vec3 use site through the newtype's traits -- the point of the feature.
        fn fill<'a>(v: &mut impl vec3::Builder<'a>, x: f32, y: f32, z: f32) {
            v.set_x(x);
            v.set_y(y);
            v.set_z(z);
        }
        fn sum<'a>(v: &impl vec3::Reader<'a>) -> f32 {
            v.get_x() + v.get_y() + v.get_z()
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        fill(&mut root.reborrow().get_top_left(), 1.0, 2.0, 3.0);
        fill(&mut root.reborrow().get_bottom_right(), 10.0, 20.0, 30.0);

        let reader = root.into_reader();
        assert_eq!(sum(&reader.reborrow().get_top_left()), 6.0);
        assert_eq!(sum(&reader.reborrow().get_bottom_right()), 60.0);
        // The two use sites occupy distinct offsets -- no aliasing.
        assert_eq!(reader.reborrow().get_top_left().get_z(), 3.0);
        assert_eq!(reader.reborrow().get_bottom_right().get_z(), 30.0);
    }

    #[test]
    fn newtype_ids_at_runtime() {
        // Each newtype module carries its node id, and a field reports the newtypes it was
        // declared with, nearest first, through runtime introspection.
        use crate::test_newtype_capnp::{
            age, aliases, chained_point, cross_file, imported_point, point, shapes, status,
            status_alias, uuid, vec3,
        };
        use crate::test_newtype_import_capnp::{imported_age, imported_id, imported_vec};
        use capnp::introspect::{Introspect, TypeVariant};

        fn field_ids(ty: capnp::introspect::Type, name: &str) -> &'static [u64] {
            let TypeVariant::Struct(raw) = ty.which() else {
                panic!("not a struct");
            };
            capnp::schema::StructSchema::new(raw)
                .get_field_by_name(name)
                .unwrap()
                .get_newtype_ids()
        }

        // An alias module's own id shadows the one its `pub use` brings in.
        assert_ne!(point::TYPE_ID, vec3::TYPE_ID);
        assert_ne!(chained_point::TYPE_ID, point::TYPE_ID);

        let a = aliases::Owned::introspect();
        assert_eq!(field_ids(a, "corner"), &[point::TYPE_ID, vec3::TYPE_ID]);
        assert_eq!(
            field_ids(a, "late"),
            &[
                crate::test_newtype_capnp::late_point::TYPE_ID,
                vec3::TYPE_ID
            ]
        );
        assert_eq!(
            field_ids(a, "chained"),
            &[chained_point::TYPE_ID, point::TYPE_ID, vec3::TYPE_ID]
        );
        assert_eq!(
            field_ids(a, "status"),
            &[status_alias::TYPE_ID, status::TYPE_ID]
        );
        assert_eq!(
            field_ids(a, "imported"),
            &[imported_point::TYPE_ID, imported_vec::TYPE_ID]
        );

        let s = shapes::Owned::introspect();
        assert_eq!(field_ids(s, "topLeft"), &[vec3::TYPE_ID]);
        assert_eq!(field_ids(s, "id"), &[uuid::TYPE_ID]);
        assert_eq!(field_ids(s, "age"), &[age::TYPE_ID]);

        let c = cross_file::Owned::introspect();
        assert_eq!(field_ids(c, "id"), &[imported_id::TYPE_ID]);
        assert_eq!(field_ids(c, "age"), &[imported_age::TYPE_ID]);
        assert_eq!(field_ids(c, "corner"), &[imported_vec::TYPE_ID]);

        // A use-site group's own members are fields too; plain ones have no newtype.
        let TypeVariant::Struct(raw) = s.which() else {
            panic!("not a struct");
        };
        let top_left = capnp::schema::StructSchema::new(raw)
            .get_field_by_name("topLeft")
            .unwrap()
            .get_type();
        assert_eq!(field_ids(top_left, "x"), &[] as &[u64]);

        // Structs without newtype fields report nothing.
        assert_eq!(
            field_ids(
                crate::test_capnp::test_all_types::Owned::introspect(),
                "int64Field"
            ),
            &[] as &[u64]
        );
    }

    #[test]
    fn newtype_alias_of_inline_newtype() {
        // `type Point = Vec3` (and chains of such aliases) re-export the aliased newtype's module,
        // so their use sites are usable wherever a Vec3 is.
        use crate::test_newtype_capnp::{
            aliases, chained_point, point, segment, status, status_alias, vec3,
        };
        use crate::test_newtype_import_capnp::imported_vec;

        fn fill<'a>(v: &mut impl vec3::Builder<'a>, x: f32, y: f32, z: f32) {
            v.set_x(x);
            v.set_y(y);
            v.set_z(z);
        }
        fn sum<'a>(v: &impl point::Reader<'a>) -> f32 {
            v.get_x() + v.get_y() + v.get_z()
        }
        fn z_of<'a>(v: &impl chained_point::Reader<'a>) -> f32 {
            v.get_z()
        }
        fn code_of<'a>(s: &impl status_alias::Reader<'a>) -> i32 {
            match s.which().unwrap() {
                status::Which::Code(c) => c,
                _ => panic!("expected the code arm"),
            }
        }
        fn from_x<'a>(s: &impl segment::Reader<'a>) -> f32 {
            use vec3::Reader as _; // `From` is bounded by point::Reader, i.e. vec3::Reader
            s.get_from().get_x()
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<aliases::Builder<'_>>();
        fill(&mut root.reborrow().get_corner(), 1.0, 2.0, 3.0);
        fill(&mut root.reborrow().get_late(), 4.0, 5.0, 6.0);
        fill(&mut root.reborrow().get_chained(), 7.0, 8.0, 9.0);
        root.reborrow().get_status().set_code(42);
        root.reborrow().get_imported().set_z(10.0);
        root.reborrow().get_segment().get_from().set_x(11.0);
        root.reborrow().get_segment().get_to().set_z(12.0);

        let reader = root.into_reader();
        assert_eq!(sum(&reader.get_corner()), 6.0);
        assert_eq!(sum(&reader.get_late()), 15.0);
        assert_eq!(z_of(&reader.get_chained()), 9.0);
        assert_eq!(z_of(&reader.get_corner()), 3.0); // a Vec3 use site is a ChainedPoint too
        assert_eq!(code_of(&reader.get_status()), 42);
        fn imported_z<'a>(v: &impl imported_vec::Reader<'a>) -> f32 {
            v.get_z()
        }
        assert_eq!(imported_z(&reader.get_imported()), 10.0);
        assert_eq!(from_x(&reader.get_segment()), 11.0);
        assert_eq!(reader.get_segment().get_to().get_z(), 12.0);
        // Distinct use sites don't overlap.
        assert_eq!(reader.get_segment().get_to().get_x(), 0.0);
    }

    #[test]
    fn newtype_dyn_erasure() {
        use crate::test_newtype_capnp::{shapes, vec3};
        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        root.reborrow().get_top_left().set_z(3.0);
        root.reborrow().get_bottom_right().set_z(9.0);

        let reader = root.into_reader();
        let tl = reader.reborrow().get_top_left();
        let br = reader.reborrow().get_bottom_right();
        // One erased type unifies both use sites.
        let anys: [&dyn vec3::Reader<'_>; 2] = [&tl, &br];
        assert_eq!(anys[0].get_z(), 3.0);
        assert_eq!(anys[1].get_z(), 9.0);
    }

    #[test]
    fn newtype_pointer_fields() {
        use crate::test_newtype_capnp::{named, shapes};

        // Access is through the traits (generic over the use site), not the concrete accessors.
        fn fill<'a>(n: &mut impl named::Builder<'a>) {
            n.set_label("widget");
            n.set_count(5);
        }
        fn check<'a>(n: &impl named::Reader<'a>) {
            assert_eq!(n.get_label().unwrap(), "widget");
            assert_eq!(n.get_count(), 5);
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        fill(&mut root.reborrow().get_named());
        let reader = root.into_reader();
        check(&reader.get_named());
    }

    #[test]
    fn newtype_struct_and_list_fields() {
        // Struct + list + text members in the traits. Building uses the concrete builder (init and
        // reborrow aren't expressible through a generic bound); reading goes through the trait.
        use crate::test_newtype_capnp::{boxed, shapes};

        fn check<'a>(b: &impl boxed::Reader<'a>) {
            assert_eq!(b.get_at().unwrap().get_lat(), 51.5);
            assert_eq!(b.get_tags().unwrap().get(1), 20);
            assert_eq!(b.get_note().unwrap(), "hi");
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        {
            let mut b = root.reborrow().get_boxed();
            {
                let mut at = b.reborrow().init_at();
                at.set_lat(51.5);
                at.set_lng(-0.1);
            }
            {
                let mut tags = b.reborrow().init_tags(2);
                tags.set(0, 10);
                tags.set(1, 20);
            }
            b.set_note("hi");
        }
        let reader = root.into_reader();
        check(&reader.get_boxed());
    }

    #[test]
    fn newtype_union_which() {
        // A union newtype exposes a shared `Which` and `which()`, over void / data / pointer arms.
        // Set and read go through the traits, generically.
        use crate::test_newtype_capnp::{shapes, status};

        fn set_code<'a>(s: &mut impl status::Builder<'a>, v: i32) {
            s.set_code(v);
        }
        fn set_label<'a>(s: &mut impl status::Builder<'a>, v: &str) {
            s.set_label(v);
        }
        fn set_pending<'a>(s: &mut impl status::Builder<'a>) {
            s.set_pending(());
        }
        fn which_of<'a>(s: &impl status::Reader<'a>) -> status::Which<'a> {
            s.which().unwrap()
        }

        // data arm
        {
            let mut message = ::capnp::message::Builder::new_default();
            let mut root = message.init_root::<shapes::Builder<'_>>();
            set_code(&mut root.reborrow().get_status(), 42);
            let reader = root.into_reader();
            let s = reader.get_status();
            match which_of(&s) {
                status::Which::Code(n) => assert_eq!(n, 42),
                _ => panic!("expected Code"),
            }
        }
        // pointer arm
        {
            let mut message = ::capnp::message::Builder::new_default();
            let mut root = message.init_root::<shapes::Builder<'_>>();
            set_label(&mut root.reborrow().get_status(), "hi");
            let reader = root.into_reader();
            let s = reader.get_status();
            match which_of(&s) {
                status::Which::Label(t) => assert_eq!(t.unwrap(), "hi"),
                _ => panic!("expected Label"),
            }
        }
        // void arm
        {
            let mut message = ::capnp::message::Builder::new_default();
            let mut root = message.init_root::<shapes::Builder<'_>>();
            set_pending(&mut root.reborrow().get_status());
            let reader = root.into_reader();
            let s = reader.get_status();
            match which_of(&s) {
                status::Which::Pending(()) => {}
                _ => panic!("expected Pending"),
            }
        }
    }

    #[test]
    fn newtype_scalar_aliases() {
        // A scalar newtype becomes an alias module usable as a real type at every position: a value
        // newtype (`Age = u16`) and a pointer newtype (`Uuid = Data`).
        use crate::test_newtype_capnp::{age, ids, shapes, uuid};
        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        root.set_age(42);
        root.set_id(&[1u8, 2, 3]);
        {
            let mut list = root.reborrow().init_ids(2);
            list.set(0, 10);
            list.set(1, 20);
        }

        let reader = root.into_reader();
        let a: age::Reader = reader.get_age(); // value alias -> u16
        assert_eq!(a, 42u16);
        let id: uuid::Reader<'_> = reader.get_id().unwrap(); // pointer alias -> data::Reader
        assert_eq!(id, &[1u8, 2, 3][..]);
        let list: ids::Reader<'_> = reader.get_ids().unwrap(); // List alias
        assert_eq!(list.get(1), 20);
    }

    #[test]
    fn newtype_struct_and_interface_aliases() {
        // Aliases of existing structs/interfaces are transparent: the alias module re-exports the
        // target (or binds its brand), so both names denote the same types.
        use crate::test_newtype_capnp::{
            alias_target, branded_alias, forward_struct, generic_target, later_struct,
            pinger_alias, struct_alias, struct_alias_alias, struct_aliases,
        };
        fn same<T>(_: core::marker::PhantomData<T>, _: core::marker::PhantomData<T>) {}
        use core::marker::PhantomData as P;
        same(P::<struct_alias::Owned>, P::<alias_target::Owned>);
        same(P::<struct_alias_alias::Owned>, P::<alias_target::Owned>);
        same(P::<forward_struct::Owned>, P::<later_struct::Owned>);
        same(
            P::<branded_alias::Owned>,
            P::<generic_target::Owned<capnp::text::Owned>>,
        );
        same(
            P::<pinger_alias::Client>,
            P::<crate::test_newtype_capnp::pinger::Client>,
        );
        // Each alias keeps its own node id (the explicit const shadows the glob re-export).
        assert_ne!(struct_alias::TYPE_ID, struct_alias_alias::TYPE_ID);

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<struct_aliases::Builder<'_>>();
        {
            let mut plain: struct_alias::Builder<'_> = root.reborrow().init_plain();
            plain.set_x(1);
            plain.set_label("one");
        }
        root.reborrow().init_forward().set_y(-2);
        root.reborrow().init_chained().set_x(3);
        root.reborrow().init_branded().set_value("four").unwrap();
        {
            let mut list = root.reborrow().init_list(2);
            list.reborrow().get(1).set_x(5);
        }

        let reader = root.into_reader();
        let plain: struct_alias::Reader<'_> = reader.get_plain().unwrap();
        assert_eq!(plain.get_x(), 1);
        assert_eq!(plain.get_label().unwrap(), "one");
        let forward: forward_struct::Reader<'_> = reader.get_forward().unwrap();
        assert_eq!(forward.get_y(), -2);
        assert_eq!(reader.get_chained().unwrap().get_x(), 3);
        let branded: branded_alias::Reader<'_> = reader.get_branded().unwrap();
        assert_eq!(branded.get_value().unwrap(), "four");
        assert_eq!(reader.get_list().unwrap().get(1).get_x(), 5);
        let dflt = reader.get_dflt().unwrap();
        assert_eq!(
            (dflt.get_x(), dflt.get_label().unwrap().to_str().unwrap()),
            (7, "dflt")
        );
        assert!(!reader.has_pinger());

        // The alias is invisible in the Rust types but still reported at runtime, nearest first.
        use capnp::introspect::{Introspect, TypeVariant};
        let TypeVariant::Struct(raw) = struct_aliases::Owned::introspect().which() else {
            panic!("not a struct");
        };
        let schema = capnp::schema::StructSchema::new(raw);
        let ids = |name| schema.get_field_by_name(name).unwrap().get_newtype_ids();
        assert_eq!(ids("plain"), &[struct_alias::TYPE_ID]);
        assert_eq!(
            ids("chained"),
            &[struct_alias_alias::TYPE_ID, struct_alias::TYPE_ID]
        );
        assert_eq!(ids("pinger"), &[pinger_alias::TYPE_ID]);
    }

    #[test]
    fn newtype_nested_members() {
        // A newtype whose members are themselves newtypes: `get_limit()`/`get_stop()` return the
        // nested `Price` trait (via associated types), so the whole thing composes generically.
        use crate::test_newtype_capnp::{order_prices, price, shapes};

        // Reads compose the two traits: the outer getter returns `Self::Limit: price::Reader`, on
        // which `get_value`/`get_scale` are the nested trait's methods (so `price::Reader` must be
        // in scope to call them).
        fn limit_value<'a>(op: &impl order_prices::Reader<'a>) -> i64 {
            use price::Reader as _;
            op.get_limit().get_value()
        }
        fn limit_scale<'a>(op: &impl order_prices::Reader<'a>) -> u16 {
            use price::Reader as _;
            op.get_limit().get_scale()
        }
        fn stop_value<'a>(op: &impl order_prices::Reader<'a>) -> i64 {
            use price::Reader as _;
            op.get_stop().get_value()
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        {
            // Building an inline group needs the concrete builder (reborrow).
            let mut p = root.reborrow().get_prices();
            {
                let mut limit = p.reborrow().get_limit();
                limit.set_value(100);
                limit.set_scale(2);
            }
            p.get_stop().set_value(500);
        }

        let reader = root.into_reader();
        let p = reader.get_prices();
        assert_eq!(limit_value(&p), 100);
        assert_eq!(limit_scale(&p), 2);
        assert_eq!(stop_value(&p), 500); // no aliasing between the two Price members
    }

    #[test]
    fn newtype_union_with_group_arm() {
        // A union newtype whose `limit` arm is itself a newtype (Price): `which()` yields a
        // `price::Reader` in that arm, all via associated types + generics.
        use crate::test_newtype_capnp::{order_type, price, shapes};

        fn describe<'a>(ot: &impl order_type::Reader<'a>) -> i64 {
            use price::Reader as _;
            match ot.which().unwrap() {
                order_type::Which::Limit(p) => p.get_value(),
                order_type::Which::Cancel(n) => n as i64,
                order_type::Which::Market(()) => -1,
            }
        }
        fn set_limit<'a>(ot: impl order_type::Builder<'a>, v: i64) {
            use price::Builder as _;
            let mut limit = ot.init_limit();
            limit.set_value(v);
        }
        fn set_cancel<'a>(ot: &mut impl order_type::Builder<'a>, n: i32) {
            ot.set_cancel(n);
        }
        fn set_market<'a>(ot: &mut impl order_type::Builder<'a>) {
            ot.set_market(());
        }

        let built = |sel: &dyn Fn(shapes::Builder<'_>)| -> i64 {
            let mut message = ::capnp::message::Builder::new_default();
            let mut root = message.init_root::<shapes::Builder<'_>>();
            sel(root.reborrow());
            describe(&root.into_reader().get_order())
        };
        assert_eq!(built(&|r| set_limit(r.get_order(), 100)), 100); // group arm -> Price
        assert_eq!(built(&|r| set_cancel(&mut r.get_order(), 7)), 7); // data arm
        assert_eq!(built(&|r| set_market(&mut r.get_order())), -1); // void arm
    }

    #[test]
    fn newtype_in_generic_struct() {
        // Newtypes stamped inside a generic struct still impl their traits and erase via
        // `as_any()`.
        use crate::test_newtype_capnp::{envelope, order_type, shapes, vec3};

        fn sum<'a>(v: &impl vec3::Reader<'a>) -> f32 {
            v.get_x() + v.get_y() + v.get_z()
        }
        fn fill<'a>(v: &mut impl vec3::Builder<'a>) {
            v.set_x(1.0);
            v.set_y(2.0);
            v.set_z(3.0);
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<envelope::Builder<'_, shapes::Owned>>();
        fill(&mut root.reborrow().get_spot());
        root.reborrow().get_prices().get_stop().set_value(9);
        root.reborrow().get_order().init_limit().set_value(5);
        let reader = root.into_reader();
        assert_eq!(sum(&reader.get_spot()), 6.0);
        assert_eq!(reader.get_spot().as_any().get_z(), 3.0);
        assert_eq!(reader.get_prices().as_any().get_stop().get_value(), 9);
        match order_type::Reader::which(&reader.get_order()).unwrap() {
            order_type::Which::Limit(p) => assert_eq!(p.get_value(), 5),
            _ => panic!("expected the limit arm"),
        }
        assert!(reader.get_order().as_any().which().is_ok());
    }

    #[test]
    fn newtype_any_reader_erasure() {
        // The erased carrier: `as_any()` collapses distinct use sites (distinct offset tables) to
        // one concrete `AnyReader` that reads offsets at runtime and still impls the trait.
        use crate::test_newtype_capnp::{shapes, vec3};

        fn sum<'a>(v: &impl vec3::Reader<'a>) -> f32 {
            v.get_x() + v.get_y() + v.get_z()
        }
        fn fill<'a>(v: &mut impl vec3::Builder<'a>, x: f32, y: f32, z: f32) {
            v.set_x(x);
            v.set_y(y);
            v.set_z(z);
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        fill(&mut root.reborrow().get_top_left(), 1.0, 2.0, 3.0);
        fill(&mut root.reborrow().get_bottom_right(), 10.0, 20.0, 30.0);
        {
            let mut b = root.reborrow().get_boxed();
            b.set_note("hi");
            b.reborrow().init_at().set_lat(51.5);
        }
        let reader = root.into_reader();

        // Two Vec3 use sites erased into one Vec of a single type.
        let anys: Vec<vec3::AnyReader<'_>> = vec![
            reader.reborrow().get_top_left().as_any(),
            reader.reborrow().get_bottom_right().as_any(),
        ];
        assert_eq!(anys[0].get_z(), 3.0); // distinct offsets, no aliasing
        assert_eq!(anys[1].get_z(), 30.0);
        assert_eq!(sum(&anys[0]), 6.0); // AnyReader impls the trait
        assert_eq!(sum(&anys[1]), 60.0);

        // Pointer fields work through the erased carrier too.
        let any = reader.get_boxed().as_any();
        assert_eq!(any.get_note().unwrap(), "hi");
        assert_eq!(any.get_at().unwrap().get_lat(), 51.5);
        assert!(any.has_note());
    }

    #[test]
    fn newtype_any_builder() {
        // The erased mutable carrier: `as_any()` on a builder yields an `AnyBuilder` that writes at
        // runtime offsets and impls the Builder trait; nested members yield a nested `AnyBuilder`.
        use crate::test_newtype_capnp::{shapes, vec3};

        fn fill<'a>(v: &mut impl vec3::Builder<'a>, x: f32, y: f32, z: f32) {
            v.set_x(x);
            v.set_y(y);
            v.set_z(z);
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        // Two distinct use sites, mutated through one erased builder type.
        fill(&mut root.reborrow().get_top_left().as_any(), 1.0, 2.0, 3.0);
        fill(
            &mut root.reborrow().get_bottom_right().as_any(),
            10.0,
            20.0,
            30.0,
        );
        // Nested AnyBuilder: init_limit() returns a price::AnyBuilder over a sub-slice.
        {
            let mut limit = root.reborrow().get_prices().as_any().init_limit();
            limit.set_value(100);
        }

        let reader = root.into_reader();
        assert_eq!(reader.reborrow().get_top_left().as_any().get_z(), 3.0);
        assert_eq!(reader.reborrow().get_bottom_right().as_any().get_z(), 30.0);
        assert_eq!(reader.get_prices().as_any().get_limit().get_value(), 100);
    }

    #[test]
    fn newtype_union_any_builder() {
        // The erased mutable union carrier: set arms (writing the discriminant at a runtime offset)
        // through `AnyBuilder`, read back through `AnyReader`.
        use crate::test_newtype_capnp::{order_type, shapes};

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        {
            let mut limit = root.reborrow().get_order().as_any().init_limit(); // group arm
            limit.set_value(100);
        }
        match root
            .reborrow()
            .into_reader()
            .get_order()
            .as_any()
            .which()
            .unwrap()
        {
            order_type::Which::Limit(p) => assert_eq!(p.get_value(), 100),
            _ => panic!("expected Limit"),
        }
        root.reborrow().get_order().as_any().set_cancel(7); // data arm
        match root.into_reader().get_order().as_any().which().unwrap() {
            order_type::Which::Cancel(n) => assert_eq!(n, 7),
            _ => panic!("expected Cancel"),
        }
    }

    #[test]
    fn newtype_any_downcast() {
        // The dynamic API reaches the same erased carriers as the typed `as_any()`: a use-site
        // group downcasts to the newtype's `AnyReader` / `AnyBuilder`, through any alias, using the
        // offset table recorded in the group's schema.
        use crate::test_newtype_capnp::{aliases, order_type, point, price, shapes, vec3};
        use capnp::{dynamic_struct, dynamic_value};

        let mut message = ::capnp::message::Builder::new_default();
        {
            let root: dynamic_value::Builder<'_> =
                message.init_root::<shapes::Builder<'_>>().into();
            let mut root: dynamic_struct::Builder<'_> = root.downcast();
            let mut bottom_right: vec3::AnyBuilder<'_> =
                root.reborrow().get_named("bottomRight").unwrap().downcast();
            bottom_right.set_x(10.0);
            bottom_right.set_z(30.0);
            let mut order: order_type::AnyBuilder<'_> =
                root.reborrow().get_named("order").unwrap().downcast();
            order.set_cancel(7);
        }
        let reader = message.get_root_as_reader::<shapes::Reader<'_>>().unwrap();
        // Written dynamically at this use site's offsets, as the typed reader sees.
        assert_eq!(reader.reborrow().get_bottom_right().get_x(), 10.0);
        assert_eq!(reader.reborrow().get_bottom_right().get_z(), 30.0);
        assert_eq!(reader.reborrow().get_top_left().get_x(), 0.0);

        let root: dynamic_value::Reader<'_> = reader.reborrow().into();
        let root: dynamic_struct::Reader<'_> = root.downcast();
        let group = |name| root.get_named(name).unwrap();
        let bottom_right: vec3::AnyReader<'_> = group("bottomRight").downcast();
        assert_eq!(bottom_right.get_z(), 30.0);
        // A union newtype: the discriminant offset comes from the schema too.
        let order: order_type::AnyReader<'_> = group("order").downcast();
        match order.which().unwrap() {
            order_type::Which::Cancel(n) => assert_eq!(n, 7),
            _ => panic!("expected Cancel"),
        }

        // A group's schema reports its newtype ids, so a caller can check before downcasting.
        let dynamic_value::Reader::Struct(top_left) = group("topLeft") else {
            panic!("not a group");
        };
        assert_eq!(top_left.get_schema().get_newtype_ids(), &[vec3::TYPE_ID]);
        let dynamic_value::Reader::Struct(prices) = group("prices") else {
            panic!("not a group");
        };
        // A nested member's use-site group is a use site in its own right.
        let limit: price::AnyReader<'_> = prices.get_named("limit").unwrap().downcast();
        assert_eq!(limit.get_value(), 0);

        // Through an alias chain: `chained` is a ChainedPoint, which is a Point, which is a Vec3.
        let mut message = ::capnp::message::Builder::new_default();
        let mut aliases_root = message.init_root::<aliases::Builder<'_>>();
        aliases_root.reborrow().get_chained().set_y(2.5);
        let root: dynamic_value::Reader<'_> = aliases_root.into_reader().into();
        let root: dynamic_struct::Reader<'_> = root.downcast();
        let chained: point::AnyReader<'_> = root.get_named("chained").unwrap().downcast();
        assert_eq!(chained.get_y(), 2.5);
    }

    #[test]
    #[should_panic(expected = "was not declared as type")]
    fn newtype_any_downcast_rejects_other_newtypes() {
        use crate::test_newtype_capnp::{shapes, status};
        use capnp::{dynamic_struct, dynamic_value};

        let mut message = ::capnp::message::Builder::new_default();
        let root: dynamic_value::Reader<'_> = message
            .init_root::<shapes::Builder<'_>>()
            .into_reader()
            .into();
        let root: dynamic_struct::Reader<'_> = root.downcast();
        let _: status::AnyReader<'_> = root.get_named("topLeft").unwrap().downcast();
    }

    #[test]
    #[should_panic(expected = "was not declared as type")]
    fn newtype_any_downcast_rejects_plain_groups() {
        use crate::test_capnp::test_groups;
        use crate::test_newtype_capnp::vec3;
        use capnp::{dynamic_struct, dynamic_value};

        let mut message = ::capnp::message::Builder::new_default();
        let root: dynamic_value::Reader<'_> = message
            .init_root::<test_groups::Builder<'_>>()
            .into_reader()
            .into();
        let root: dynamic_struct::Reader<'_> = root.downcast();
        let _: vec3::AnyReader<'_> = root.get_named("groups").unwrap().downcast();
    }

    #[test]
    fn newtype_explicit_defaults() {
        // A newtype field with an explicit default (`scale = 100`) reads it when unset -- via the
        // concrete reader, the trait, and the erased `AnyReader`.
        use crate::test_newtype_capnp::{priced, shapes};

        fn scale_of<'a>(p: &impl priced::Reader<'a>) -> u16 {
            p.get_scale()
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        root.reborrow().get_priced().set_amount(7); // scale left unset

        let reader = root.into_reader();
        let p = reader.reborrow().get_priced();
        assert_eq!(p.get_amount(), 7);
        assert_eq!(p.get_scale(), 100); // concrete
        assert_eq!(scale_of(&p), 100); // trait
        assert_eq!(reader.get_priced().as_any().get_scale(), 100); // erased carrier
    }

    #[test]
    fn newtype_incomplete_mapping() {
        // An incomplete `@[...]` leaves `scale` unmapped; it reads its default (100) through the
        // trait and `AnyReader`, and `set_scale` on the erased builder panics ("not mapped").
        use crate::test_newtype_capnp::{priced, shapes};

        fn scale_of<'a>(p: &impl priced::Reader<'a>) -> u16 {
            p.get_scale()
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<shapes::Builder<'_>>();
        root.reborrow().get_priced_partial().set_amount(5); // amount mapped; scale unmapped

        let reader = root.into_reader();
        let pp = reader.reborrow().get_priced_partial();
        assert_eq!(pp.get_amount(), 5);
        assert_eq!(scale_of(&pp), 100); // unmapped -> default, via the trait
        assert_eq!(reader.get_priced_partial().as_any().get_scale(), 100); // and via AnyReader
    }

    #[test]
    #[should_panic(expected = "not mapped")]
    fn newtype_incomplete_mapping_set_panics() {
        use crate::test_newtype_capnp::{priced, shapes};
        let mut message = ::capnp::message::Builder::new_default();
        let root = message.init_root::<shapes::Builder<'_>>();
        // Setting an unmapped leaf through the erased builder panics (mirrors the C++ assert).
        priced::Builder::set_scale(&mut root.get_priced_partial().as_any(), 5);
    }

    #[test]
    fn newtype_cross_file() {
        // The newtypes used by `CrossFile` are defined in test-newtype-import.capnp. This only
        // compiles if the compiler pulled their `type` nodes (and the group's template) into this
        // file's request, and if codegen resolved the imported alias modules / wrapper traits.
        use crate::test_newtype_capnp::cross_file;
        use crate::test_newtype_import_capnp::{imported_age, imported_id, imported_vec};

        // Group newtype accessed generically through its imported traits.
        fn fill<'a>(v: &mut impl imported_vec::Builder<'a>, x: f32, y: f32, z: f32) {
            v.set_x(x);
            v.set_y(y);
            v.set_z(z);
        }
        fn sum<'a>(v: &impl imported_vec::Reader<'a>) -> f32 {
            v.get_x() + v.get_y() + v.get_z()
        }

        let mut message = ::capnp::message::Builder::new_default();
        let mut root = message.init_root::<cross_file::Builder<'_>>();
        root.set_age(77);
        root.set_id(&[9u8, 8, 7]);
        fill(&mut root.reborrow().get_corner(), 1.25, 2.5, 3.75);

        let reader = root.into_reader();
        let age: imported_age::Reader = reader.get_age(); // imported value alias -> u16
        assert_eq!(age, 77u16);
        let id: imported_id::Reader<'_> = reader.get_id().unwrap(); // imported pointer alias
        assert_eq!(id, &[9u8, 8, 7][..]);
        assert_eq!(sum(&reader.reborrow().get_corner()), 7.5);

        // Erasure to the imported AnyReader also works cross-file.
        let any = reader.get_corner().as_any();
        assert_eq!(any.get_z(), 3.75);
    }

    #[test]
    fn newtype_in_method_params_and_results() {
        // An interface method's parameters and results are ordinary structs, so a newtype used in a
        // method slot gets the same generated API as one used in a plain struct field. The test
        // crate has no RPC runtime, so this drives the generated parameter/result structs directly
        // -- enough to prove the newtype codegen reaches a method's parameter/result slots.
        use crate::test_newtype_capnp::{
            age, order_type, place_params, place_results, registry, uuid, vec3,
        };

        // Group/union newtypes are accessed generically through their traits, as at any use site.
        fn fill<'a>(v: &mut impl vec3::Builder<'a>, x: f32, y: f32, z: f32) {
            v.set_x(x);
            v.set_y(y);
            v.set_z(z);
        }
        fn sum<'a>(v: &impl vec3::Reader<'a>) -> f32 {
            v.get_x() + v.get_y() + v.get_z()
        }
        fn set_cancel<'a>(ot: &mut impl order_type::Builder<'a>, n: i32) {
            ot.set_cancel(n);
        }
        fn cancel_of<'a>(ot: &impl order_type::Reader<'a>) -> i32 {
            match ot.which().unwrap() {
                order_type::Which::Cancel(n) => n,
                _ => panic!("expected Cancel"),
            }
        }

        // Scalar newtypes (Uuid = Data, Age = UInt16) in an inline parameter list...
        {
            let mut message = ::capnp::message::Builder::new_default();
            let mut params = message.init_root::<registry::lookup_params::Builder<'_>>();
            params.set_id(&[1u8, 2, 3, 4]);
            params.set_age(41);
            let reader = params.into_reader();
            let id: uuid::Reader<'_> = reader.reborrow().get_id().unwrap();
            assert_eq!(id, &[1u8, 2, 3, 4][..]);
            let a: age::Reader = reader.get_age();
            assert_eq!(a, 41u16);
        }
        // ...and in an inline result list.
        {
            let mut message = ::capnp::message::Builder::new_default();
            let mut results = message.init_root::<registry::lookup_results::Builder<'_>>();
            results.set_found_id(&[9u8, 8, 7]);
            results.set_found_age(42);
            let reader = results.into_reader();
            assert_eq!(reader.reborrow().get_found_id().unwrap(), &[9u8, 8, 7][..]);
            let a: age::Reader = reader.get_found_age();
            assert_eq!(a, 42u16);
        }

        // Group newtype (Vec3) + scalar newtype (Uuid) via a named parameter struct.
        {
            let mut message = ::capnp::message::Builder::new_default();
            let mut params = message.init_root::<place_params::Builder<'_>>();
            params.set_tag(&[0xab_u8]);
            fill(&mut params.reborrow().get_spot(), 1.0, 2.0, 3.0);
            let reader = params.into_reader();
            assert_eq!(sum(&reader.reborrow().get_spot()), 6.0);
            assert_eq!(reader.get_tag().unwrap(), &[0xab_u8][..]);
        }

        // Group newtype (Vec3) + union newtype (OrderType) via a named result struct.
        {
            let mut message = ::capnp::message::Builder::new_default();
            let mut results = message.init_root::<place_results::Builder<'_>>();
            fill(&mut results.reborrow().get_echo(), 2.0, 4.0, 6.0);
            set_cancel(&mut results.reborrow().get_kind(), 99);

            let reader = results.into_reader();
            assert_eq!(sum(&reader.reborrow().get_echo()), 12.0);
            assert_eq!(cancel_of(&reader.get_kind()), 99);
        }
    }
}
