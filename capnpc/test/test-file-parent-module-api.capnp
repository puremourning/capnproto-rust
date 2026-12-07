@0xd8ff274e284c0ec1;

# Included in the `file_parent_module_api` submodule by a per-file parent module, while the
# file it imports is included at the crate root. Its references to that file must resolve
# there.

using Base = import "test-file-parent-module-base.capnp";

struct Api {
  base @0 :Base.Base;
}
