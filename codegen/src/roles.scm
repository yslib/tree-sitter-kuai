;; More specific captures follow the identifier default.
(identifier) @variable
(integer_literal) @number
(float_literal) @number.float
(string_literal) @string
(comment) @spell @comment

(path (identifier) @module)
(env_decl (identifier) @module)
(env_member (identifier) @variable.member)
(attribute_item (path (identifier) @attribute .))
(frame_pattern (identifier) @type.parameter)
(shape_item (identifier) @type.parameter)
(func_proto (identifier) @function)
(param (identifier) @variable.parameter)
(argument (identifier) @variable.parameter)
(field_decl (identifier) @variable.member)
(member_access (identifier) @variable.member)
(struct_decl (identifier) @type)
(named_type (identifier) @type)
(generic_param (identifier) @type.parameter)
(dim_decl (identifier) @constant)
(dim_atom (identifier) @constant)
([(dim_atom (identifier) @constant.builtin)
  (frame_pattern (identifier) @constant.builtin)]
 (#eq? @constant.builtin "_"))
(for_stmt (identifier) @variable.parameter)
(pattern (identifier) @variable.parameter)

;; A postfix chain can end in an ordinary, qualified or method call.
(postfix_expr (identifier) @module . (namespace_access))
(postfix_expr (namespace_access (identifier) @module) . (namespace_access))
(postfix_expr (identifier) @function.call . (call_op))
(postfix_expr (namespace_access (identifier) @function.call) . (call_op))
(postfix_expr (member_access (identifier) @function.method.call) . (call_op))
