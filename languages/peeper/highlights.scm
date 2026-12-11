(doc_comment) @comment.doc
(line_comment) @comment
(block_comment) @comment

(string_literal) @string
(c_string_literal) @string
(char_literal) @constant
(byte_literal) @constant
(number_literal) @number
(boolean_literal) @boolean
(none_literal) @constant.builtin

[
  "import"
  "type"
  "fn"
  "struct"
  "enum"
  "union"
  "error"
  "if"
  "else"
  "match"
  "for"
  "break"
  "continue"
  "return"
  "catch"
  "orelse"
  "as"
  "defer"
  "panic"
  "unsafe"
  "where"
] @keyword

[
  (const)
  (let)
  (mut)
  (in)
  (is)
  (comptime)
  (move)
  (iface)
] @keyword

[
  "="
  "+="
  "-="
  "*="
  "/="
  "%="
  "!"
  "!!"
  "?"
  "??"
  "@"
  "&"
  "+"
  "++"
  "-"
  "--"
  "*"
  "/"
  "%"
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "&&"
  "||"
  "|>"
  "<<"
  ">>"
  "|"
  "^"
  "~"
  "::"
  "..."
  ".."
  "..="
  "=>"
] @operator

["(" ")" "[" "]" "{" "}"] @punctuation.bracket
["," ";" ":" "."] @punctuation.delimiter

(range_expression ":" @operator)

(attribute
  "#" @punctuation.special
  name: (identifier) @attribute)

(struct_declaration
  name: (identifier) @type)

(interface_declaration
  name: (identifier) @type)

(enum_declaration
  name: (identifier) @type)

(type_declaration
  name: (identifier) @type)

(named_type (identifier) @type
 (#not-eq? @type "map"))

(generic_type
  name: (identifier) @type
  (#not-eq? @type "map"))

(generic_type
  name: (scoped_identifier
    name: (identifier) @type))

(named_type
  (scoped_identifier
    name: (identifier) @type))

; Box::<i32>::{} and Box::<i32>::new: the name given types is a type.
(struct_literal
  type: (generic_path
    name: [(identifier) @type (scoped_identifier name: (identifier) @type)]))

(scoped_identifier
  scope: (generic_path
    name: [(identifier) @type (scoped_identifier name: (identifier) @type)]))

(scoped_identifier
  scope: (identifier) @type)

(scoped_identifier
  scope: (scoped_identifier
    name: (identifier) @type))

(named_type
  (scoped_identifier
    scope: (identifier) @type))

(named_type
  (scoped_identifier
    scope: (scoped_identifier
      name: (identifier) @type)))

((identifier) @type.builtin
 (#any-of? @type.builtin
  "bool" "char" "string" "str" "cstr" "Self"
  "u8" "u16" "u32" "u64" "u128" "usize"
  "i8" "i16" "i32" "i64" "i128" "isize"
  "f32" "f64" "void"))

(raw_pointer_type "rawptr" @type.builtin)
(str_type) @type.builtin

(function_declaration
  owner: (identifier) @type)

(function_declaration
  name: (identifier) @function)

(interface_method
  name: (identifier) @function)

(call_expression
  function: (identifier) @function)

(call_expression
  function: (scoped_identifier
    name: (identifier) @function))

(call_expression
  function: (selector_expression
    field: (identifier) @function))

; Max::<i32>(x): a call with the types it is given.
(call_expression
  function: (generic_path
    name: (identifier) @function))

(call_expression
  function: (generic_path
    name: (scoped_identifier
      name: (identifier) @function)))

(ERROR
  (identifier) @function
  (argument_list))

(ERROR
  (scoped_identifier
    name: (identifier) @function)
  (argument_list))

(ERROR
  (selector_expression
    field: (identifier) @function)
  (argument_list))

(binary_expression
  left: (identifier) @function
  (ERROR)
  right: (parenthesized_expression))

(binary_expression
  left: (scoped_identifier
    name: (identifier) @function)
  (ERROR)
  right: (parenthesized_expression))

(binary_expression
  left: (selector_expression
    field: (identifier) @function)
  (ERROR)
  right: (parenthesized_expression))

(typed_parameter
  name: (identifier) @variable.parameter)

; A special name, not a keyword: tagged as Rust tags its `self`.
(self) @variable.special

(return_origin_clause
  source: (identifier) @variable.parameter)

(lambda_parameter
  name: (identifier) @variable.parameter)

(type_parameter
  name: (identifier) @type)

; where T: Shape, T: Sized(8): an interface is a type; with arguments, a function.
(where_item
  subject: (identifier) @type)

(where_item
  constraint: (identifier) @type
  !arguments)

(where_item
  constraint: (scoped_identifier
    name: (identifier) @type)
  !arguments)

(where_item
  constraint: (identifier) @function
  arguments: (argument_list))

(where_item
  constraint: (scoped_identifier
    name: (identifier) @function)
  arguments: (argument_list))

(labeled_statement
  label: (identifier) @label)

(let_clause
  name: (identifier) @variable)

(const_clause
  name: (identifier) @constant)

(const_declaration
  name: (identifier) @constant)

(field_declaration
  name: (identifier) @property)

(named_field_initializer
  name: (identifier) @property)

(enum_variant
  name: (identifier) @constructor)

(variant_case
  path: (scoped_identifier
    name: (identifier) @constructor))

; Box::<i32>::name is a type's function, not a variant.
(expression/scoped_identifier
  scope: [(generic_type) (scoped_identifier)]
  name: (identifier) @constructor)

; Shape::Circle::(2) and Shape::Circle::(r) => {}: the last name is a case.
(path_value
  path: (scoped_identifier
    name: (identifier) @constructor))

(path_pattern
  path: (scoped_identifier
    name: (identifier) @constructor))

(path_pattern
  binding: (identifier) @variable)

(present_pattern
  binding: (identifier) @variable)

(match_arm
  binding: (identifier) @variable)

(destructure_field
  name: (identifier) @property)

(destructure_field
  binding: (identifier) @variable)

(array_pattern
  binding: (identifier) @variable)

(tuple_pattern
  binding: (identifier) @variable)

(fallback_pattern) @variable.special

((identifier) @keyword
 (#any-of? @keyword
  "import" "type" "const" "let" "mut" "fn"
  "struct" "iface" "enum" "union" "error"
  "if" "else" "match" "for" "in" "is"
  "break" "continue" "return" "comptime" "move"
  "catch" "orelse" "as" "defer" "panic" "unsafe" "where"))
