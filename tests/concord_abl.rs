use maelstrom_concord::concord::abl::{
    Expression, ExpressionError, Operator, Polarity, SupportType, ViewMode,
};

#[test]
fn operators_match_alliance_codes_and_arities() {
    let operators = [
        (Operator::Or, 0, 2),
        (Operator::And, 1, 2),
        (Operator::Xor, 2, 2),
        (Operator::Not, 3, 1),
        (Operator::Nor, 4, 2),
        (Operator::Nand, 5, 2),
        (Operator::Nxor, 6, 2),
        (Operator::Stable, 7, 1),
        (Operator::Af, 8, 1),
        (Operator::Ag, 9, 1),
        (Operator::Ax, 10, 1),
        (Operator::Au, 11, 2),
        (Operator::Ef, 12, 1),
        (Operator::Eg, 13, 1),
        (Operator::Ex, 14, 1),
        (Operator::Eu, 15, 2),
    ];

    for (operator, code, arity) in operators {
        assert_eq!(operator.code(), code);
        assert_eq!(Operator::from_code(code), Some(operator));
        assert_eq!(operator.arity(), arity);
    }

    assert_eq!(Operator::from_code(-1), None);
    assert_eq!(Operator::from_code(16), None);
    assert_eq!(Operator::MAX_OPERATOR, 16);
}

#[test]
fn polarity_view_and_support_codes_match_alliance_header() {
    assert_eq!(Polarity::Negative.code(), 0);
    assert_eq!(Polarity::Positive.code(), 1);
    assert_eq!(Polarity::from_code(0), Some(Polarity::Negative));
    assert_eq!(Polarity::from_code(1), Some(Polarity::Positive));
    assert_eq!(Polarity::from_code(2), None);

    assert_eq!(ViewMode::Infix.code(), 0);
    assert_eq!(ViewMode::Prefix.code(), 1);
    assert_eq!(ViewMode::Postfix.code(), 2);
    assert_eq!(ViewMode::Vhdl.code(), 3);
    assert_eq!(ViewMode::from_code(0), Some(ViewMode::Infix));
    assert_eq!(ViewMode::from_code(1), Some(ViewMode::Prefix));
    assert_eq!(ViewMode::from_code(2), Some(ViewMode::Postfix));
    assert_eq!(ViewMode::from_code(3), Some(ViewMode::Vhdl));
    assert_eq!(ViewMode::from_code(4), None);

    assert_eq!(SupportType::Chain.code(), 0);
    assert_eq!(SupportType::PType.code(), 1);
    assert_eq!(SupportType::from_code(0), Some(SupportType::Chain));
    assert_eq!(SupportType::from_code(1), Some(SupportType::PType));
    assert_eq!(SupportType::from_code(2), None);
}

#[test]
fn atom_constructors_preserve_names_and_alliance_special_atoms() {
    let atom = Expression::atom("data[3]");
    assert_eq!(atom, Expression::Atom("data[3]".into()));
    assert_eq!(atom.operator(), None);
    assert!(atom.operands().is_empty());
    assert_eq!(Expression::zero(), Expression::Atom("'0'".into()));
    assert_eq!(Expression::one(), Expression::Atom("'1'".into()));
    assert_eq!(Expression::dont_care(), Expression::Atom("'d'".into()));
    assert_eq!(Expression::tristate(), Expression::Atom("'z'".into()));
}

#[test]
fn unary_and_binary_constructors_preserve_alliance_operand_order() {
    let lhs = Expression::atom("lhs");
    let rhs = Expression::atom("rhs");

    let binary = Expression::binary(Operator::Or, lhs.clone(), rhs.clone()).unwrap();
    assert_eq!(binary.operator(), Some(Operator::Or));
    assert_eq!(binary.operands(), &[lhs.clone(), rhs.clone()]);

    let temporal = Expression::binary(Operator::Au, lhs.clone(), rhs.clone()).unwrap();
    assert_eq!(temporal.operands(), &[lhs.clone(), rhs.clone()]);

    let unary = Expression::unary(Operator::Stable, lhs.clone()).unwrap();
    assert_eq!(unary.operator(), Some(Operator::Stable));
    assert_eq!(unary.operands(), &[lhs]);

    assert_eq!(
        Expression::binary(Operator::Not, Expression::zero(), Expression::one()),
        Err(ExpressionError::WrongArity {
            operator: Operator::Not,
            expected: 1,
            actual: 2,
        })
    );
    assert_eq!(
        Expression::unary(Operator::And, rhs),
        Err(ExpressionError::WrongArity {
            operator: Operator::And,
            expected: 2,
            actual: 1,
        })
    );
}

#[test]
fn xor_constructor_expands_xor_and_nxor_like_alliance() {
    let left = Expression::atom("left");
    let right = Expression::atom("right");

    let expected_xor = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::And, left.clone().logical_not(), right.clone()).unwrap(),
        Expression::binary(Operator::And, left.clone(), right.clone().logical_not()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        Expression::xor_binary(Operator::Xor, left.clone(), right.clone()),
        Ok(expected_xor)
    );

    let expected_nxor = Expression::binary(
        Operator::Or,
        Expression::binary(
            Operator::And,
            left.clone().logical_not(),
            right.clone().logical_not(),
        )
        .unwrap(),
        Expression::binary(Operator::And, left.clone(), right.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        Expression::xor_binary(Operator::Nxor, left.clone(), right.clone()),
        Ok(expected_nxor)
    );

    let expected_literal_xor = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::And, Expression::one(), Expression::one()).unwrap(),
        Expression::binary(Operator::And, Expression::zero(), Expression::zero()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        Expression::xor_binary(Operator::Xor, Expression::zero(), Expression::one()),
        Ok(expected_literal_xor)
    );
    assert_eq!(
        Expression::xor_binary(Operator::Or, left, right),
        Err(ExpressionError::InvalidXorOperator {
            operator: Operator::Or,
        })
    );
}

#[test]
fn optimized_constructors_match_alliance_flattening_and_negation_rules() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let c = Expression::atom("c");

    let nested_or = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap(),
        c.clone(),
    )
    .unwrap();
    assert_eq!(
        Expression::optimized_binary(
            Operator::Or,
            Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap(),
            c.clone(),
        ),
        Ok(Expression::Operation {
            operator: Operator::Or,
            operands: vec![a.clone(), b.clone(), c.clone()],
        })
    );
    assert_eq!(
        Expression::optimized_binary(Operator::Nor, nested_or.clone(), c.clone()),
        Ok(Expression::binary(Operator::Nor, nested_or, c.clone()).unwrap())
    );

    let nested_au = Expression::binary(
        Operator::Au,
        Expression::binary(Operator::Au, a.clone(), b.clone()).unwrap(),
        c.clone(),
    )
    .unwrap();
    assert_eq!(
        Expression::optimized_binary(
            Operator::Au,
            Expression::binary(Operator::Au, a.clone(), b.clone()).unwrap(),
            c.clone(),
        ),
        Ok(nested_au)
    );

    assert_eq!(
        Expression::optimized_not(Expression::zero()),
        Expression::one()
    );
    assert_eq!(
        Expression::optimized_not(Expression::unary(Operator::Not, a.clone()).unwrap()),
        a.clone()
    );
    let stable = Expression::unary(Operator::Stable, a.clone()).unwrap();
    assert_eq!(
        Expression::optimized_not(stable.clone()),
        Expression::unary(Operator::Not, stable).unwrap()
    );
    let malformed_not = Expression::Operation {
        operator: Operator::Not,
        operands: Vec::new(),
    };
    assert_eq!(
        Expression::optimized_not(malformed_not.clone()),
        malformed_not
    );
    assert_eq!(
        Expression::optimized_not(Expression::binary(Operator::Nor, b.clone(), c.clone()).unwrap()),
        Expression::binary(Operator::Or, b.clone(), c.clone()).unwrap()
    );
    assert_eq!(
        Expression::optimized_not(Expression::tristate()),
        Expression::unary(Operator::Not, Expression::tristate()).unwrap()
    );

    let expected_nxor = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::And, Expression::one(), Expression::zero()).unwrap(),
        Expression::binary(Operator::And, Expression::zero(), Expression::one()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        Expression::optimized_xor_binary(Operator::Nxor, Expression::zero(), Expression::one()),
        Ok(expected_nxor)
    );
    let expected_xor = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::And, Expression::one(), Expression::one()).unwrap(),
        Expression::binary(Operator::And, Expression::zero(), Expression::zero()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        Expression::optimized_xor_binary(Operator::Xor, Expression::zero(), Expression::one()),
        Ok(expected_xor)
    );
    assert_eq!(
        Expression::optimized_unary(Operator::Stable, b.clone()),
        Ok(Expression::unary(Operator::Stable, b.clone()).unwrap())
    );
    assert_eq!(
        Expression::optimized_unary(Operator::Not, b.clone()),
        Ok(Expression::unary(Operator::Not, b.clone()).unwrap())
    );

    assert_eq!(
        Expression::optimized_binary(Operator::Not, b.clone(), c.clone()),
        Err(ExpressionError::WrongArity {
            operator: Operator::Not,
            expected: 1,
            actual: 2,
        })
    );
    assert_eq!(
        Expression::optimized_unary(Operator::Or, b.clone()),
        Err(ExpressionError::WrongArity {
            operator: Operator::Or,
            expected: 2,
            actual: 1,
        })
    );
    assert_eq!(
        Expression::optimized_xor_binary(Operator::Or, b, c),
        Err(ExpressionError::InvalidXorOperator {
            operator: Operator::Or,
        })
    );
}

#[test]
fn expression_mapping_and_predicates_visit_direct_operands_like_alliance() {
    let left =
        Expression::binary(Operator::And, Expression::atom("a"), Expression::atom("b")).unwrap();
    let right = Expression::unary(Operator::Not, Expression::atom("c")).unwrap();
    let expression = Expression::binary(Operator::Or, left.clone(), right.clone()).unwrap();

    let visited = std::cell::RefCell::new(Vec::new());
    expression.for_each_operand(|operand| {
        visited.borrow_mut().push(operand.operator());
    });
    assert_eq!(
        visited.borrow().as_slice(),
        [Some(Operator::And), Some(Operator::Not)]
    );

    let mapped = expression.map_operands_as(Operator::Xor, |operand| Expression::Operation {
        operator: Operator::Not,
        operands: vec![operand.clone()],
    });
    assert_eq!(
        mapped,
        Expression::Operation {
            operator: Operator::Xor,
            operands: vec![
                Expression::unary(Operator::Not, right).unwrap(),
                Expression::unary(Operator::Not, left).unwrap(),
            ],
        }
    );

    visited.borrow_mut().clear();
    assert!(expression.any_operand(|operand| {
        visited.borrow_mut().push(operand.operator());
        operand.operator() == Some(Operator::Not)
    }));
    assert_eq!(
        visited.borrow().as_slice(),
        [Some(Operator::And), Some(Operator::Not)]
    );

    visited.borrow_mut().clear();
    assert!(!expression.all_operands(|operand| {
        visited.borrow_mut().push(operand.operator());
        operand.operator() == Some(Operator::Not)
    }));
    assert_eq!(visited.borrow().as_slice(), [Some(Operator::And)]);

    visited.borrow_mut().clear();
    assert!(expression.all_operands(|operand| {
        visited.borrow_mut().push(operand.operator());
        operand.operator().is_some()
    }));
    assert_eq!(
        visited.borrow().as_slice(),
        [Some(Operator::And), Some(Operator::Not)]
    );

    let atom = Expression::atom("root");
    assert!(!atom.any_operand(|_| panic!("atom has no operands")));
    assert!(atom.all_operands(|_| panic!("atom has no operands")));
}

#[test]
fn expression_substitution_like_alliance() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let c = Expression::atom("c");
    let expr = Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap();
    let replacement = Expression::binary(Operator::And, c.clone(), c.clone()).unwrap();
    let substituted = expr.substitute("a", &replacement);
    let expected = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::And, c.clone(), c.clone()).unwrap(),
        b,
    )
    .unwrap();
    assert_eq!(substituted, expected);
}

#[test]
fn expression_flatten_like_alliance() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let c = Expression::atom("c");
    let nested = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap(),
        c.clone(),
    )
    .unwrap();
    let flattened = nested.flatten();
    assert_eq!(
        flattened,
        Expression::Operation {
            operator: Operator::Or,
            operands: vec![a.clone(), b.clone(), c.clone()],
        }
    );

    // Negative operator should not flatten
    let nested_nor = Expression::binary(
        Operator::Nor,
        Expression::binary(Operator::Nor, a.clone(), b.clone()).unwrap(),
        c.clone(),
    )
    .unwrap();
    let flattened_nor = nested_nor.flatten();
    assert_eq!(flattened_nor, nested_nor);

    // Unary operator should not flatten
    let unary = Expression::unary(Operator::Not, a.clone()).unwrap();
    assert_eq!(unary.flatten(), unary);
}

#[test]
fn expression_infix_formatting_matches_operator_names() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let operator_names = [
        (Operator::Or, "or"),
        (Operator::And, "and"),
        (Operator::Xor, "xor"),
        (Operator::Not, "not"),
        (Operator::Nor, "nor"),
        (Operator::Nand, "nand"),
        (Operator::Nxor, "nxor"),
        (Operator::Stable, "stable"),
        (Operator::Af, "af"),
        (Operator::Ag, "ag"),
        (Operator::Ax, "ax"),
        (Operator::Au, "au"),
        (Operator::Ef, "ef"),
        (Operator::Eg, "eg"),
        (Operator::Ex, "ex"),
        (Operator::Eu, "eu"),
    ];

    for (operator, name) in operator_names {
        let expression = Expression::Operation {
            operator,
            operands: vec![a.clone(), b.clone()],
        };
        assert_eq!(expression.to_infix(), format!("{name} (a , b)"));
    }
}

#[test]
fn expression_views_match_alliance_prefix_postfix_infix_and_vhdl_forms() {
    let left = Expression::atom("left");
    let right = Expression::atom("right");
    let disjunction = Expression::binary(Operator::Or, left.clone(), right.clone())
        .expect("OR should accept two operands");

    assert_eq!(
        disjunction
            .to_view(ViewMode::Prefix)
            .expect("prefix view should format a binary expression"),
        "(OR left right)"
    );
    assert_eq!(
        disjunction
            .to_view(ViewMode::Postfix)
            .expect("postfix view should format a binary expression"),
        "(left right OR)"
    );
    assert_eq!(
        disjunction
            .to_view(ViewMode::Infix)
            .expect("infix view should format a binary expression"),
        "(left OR right)"
    );
    assert_eq!(
        disjunction
            .to_view(ViewMode::Vhdl)
            .expect("VHDL view should format a binary expression"),
        "(left OR right)"
    );

    let negated_disjunction =
        Expression::binary(Operator::Nor, left, right).expect("NOR should accept two operands");
    assert_eq!(
        negated_disjunction
            .to_view(ViewMode::Vhdl)
            .expect("VHDL view should map NOR to NOT of OR"),
        "NOT(left OR right)"
    );
    for (operator, expected) in [
        (Operator::Nand, "NOT(left AND right)"),
        (Operator::Nxor, "NOT(left XOR right)"),
    ] {
        assert_eq!(
            Expression::binary(
                operator,
                Expression::atom("left"),
                Expression::atom("right")
            )
            .expect("binary negated operator should accept two operands")
            .to_view(ViewMode::Vhdl)
            .expect("VHDL view should negate the corresponding binary operation"),
            expected,
            "{operator:?} should format as a negated VHDL operation"
        );
    }
    assert_eq!(
        Expression::unary(Operator::Stable, Expression::atom("signal"))
            .expect("STABLE should accept one operand")
            .to_view(ViewMode::Vhdl)
            .expect("VHDL view should use the STABLE attribute form"),
        "(x_signal'STABLE)"
    );

    let negation = Expression::unary(Operator::Not, Expression::atom("signal"))
        .expect("NOT should accept one operand");
    for (mode, expected) in [
        (ViewMode::Prefix, "(NOT signal)"),
        (ViewMode::Postfix, "(signal NOT)"),
        (ViewMode::Infix, "(NOT signal)"),
        (ViewMode::Vhdl, "NOT(x_signal)"),
    ] {
        assert_eq!(
            negation.to_view(mode),
            Ok(expected.to_owned()),
            "unary NOT should format in {mode:?} mode"
        );
    }

    assert_eq!(
        Expression::unary(Operator::Ag, Expression::atom("state"))
            .expect("AG should accept one operand")
            .to_view(ViewMode::Vhdl),
        Ok("AG(state)".to_owned()),
        "non-STABLE unary VHDL views should use function-call syntax"
    );
}

#[test]
fn expression_views_propagate_errors_from_nested_unary_operands() {
    let malformed_operand = Expression::Operation {
        operator: Operator::Not,
        operands: Vec::new(),
    };
    let expected_error = ExpressionError::WrongArity {
        operator: Operator::Not,
        expected: 1,
        actual: 0,
    };

    for (outer_operator, mode) in [
        (Operator::Not, ViewMode::Infix),
        (Operator::Stable, ViewMode::Vhdl),
        (Operator::Ag, ViewMode::Vhdl),
    ] {
        let nested_expression = Expression::Operation {
            operator: outer_operator,
            operands: vec![malformed_operand.clone()],
        };
        assert_eq!(
            nested_expression.to_view(mode),
            Err(expected_error),
            "{outer_operator:?} should propagate a malformed operand in {mode:?} mode"
        );
    }
}

#[test]
fn operand_mutation_matches_alliance_queue_head_and_indexed_delete() {
    let first = Expression::atom("first");
    let second = Expression::atom("second");
    let third = Expression::atom("third");
    let mut operation = Expression::Operation {
        operator: Operator::Or,
        operands: vec![first.clone(), second.clone()],
    };

    operation
        .append_operand(third.clone())
        .expect("appending to an operation should succeed");
    assert_eq!(
        operation.operands(),
        &[first.clone(), second.clone(), third.clone()]
    );
    assert_eq!(operation.operand(2), Some(&third));
    assert_eq!(operation.remove_operand(1), Some(second));
    assert_eq!(operation.operands(), &[first.clone(), third.clone()]);
    assert_eq!(operation.remove_operand(2), None);

    operation
        .prepend_operand(Expression::atom("head"))
        .expect("head insertion into an operation should succeed");
    assert_eq!(
        operation.operands(),
        &[Expression::atom("head"), first.clone(), third.clone()]
    );
    assert_eq!(operation.duplicate(), operation);

    let mut atom = Expression::atom("atom");
    assert_eq!(
        atom.append_operand(Expression::zero()),
        Err(ExpressionError::NotOperation)
    );
    assert_eq!(atom.remove_operand(0), None);
    assert_eq!(
        atom.prepend_operand(Expression::zero()),
        Err(ExpressionError::NotOperation)
    );
    assert_eq!(
        ExpressionError::NotOperation.to_string(),
        "atoms cannot contain operands"
    );
}

#[test]
fn expression_errors_have_actionable_display_messages() {
    assert_eq!(
        ExpressionError::WrongArity {
            operator: Operator::Or,
            expected: 2,
            actual: 1,
        }
        .to_string(),
        "operator or expects 2 operands, received 1"
    );
    assert_eq!(
        ExpressionError::InvalidXorOperator {
            operator: Operator::And,
        }
        .to_string(),
        "operator and is not XOR or NXOR"
    );
    assert_eq!(
        ExpressionError::UnsupportedPolarityOperator {
            operator: Operator::Au,
        }
        .to_string(),
        "operator au has no polarity complement"
    );
}

#[test]
fn vhdl_identifier_and_vector_names_match_alliance_rules() {
    assert_eq!(Expression::vhdl_name("data[3]"), "datax3x");
    assert_eq!(Expression::vhdl_name("9-lives"), "x9xlives");
    assert_eq!(Expression::vhdl_name("a__b_"), "a_xb_x");
    assert_eq!(Expression::vhdl_name("or"), "x_or");
    assert_eq!(Expression::vhdl_name("bus 12"), "bus(12)");
    assert_eq!(Expression::vhdl_name(""), "x");
    assert_eq!(
        Expression::vhdl_vector("bus  -12 trailing"),
        Some(("bus".into(), -12))
    );
    assert_eq!(
        Expression::vhdl_vector("bus invalid"),
        Some(("bus".into(), 0))
    );
    assert_eq!(Expression::vhdl_vector("bus"), None);
    assert_eq!(Expression::vhdl_vector("bus 9223372036854775808"), None);

    assert_eq!(
        Expression::atom("or")
            .to_view(ViewMode::Vhdl)
            .expect("VHDL view should escape reserved atom names"),
        "x_or"
    );
    assert_eq!(
        Expression::zero()
            .to_view(ViewMode::Vhdl)
            .expect("VHDL view should preserve special literal spellings"),
        "'0'"
    );
}

#[test]
fn view_formatting_wraps_long_output_and_reports_malformed_unary_operators() {
    let long_atom = Expression::atom("a".repeat(48));
    let wrapped = Expression::binary(Operator::Or, long_atom, Expression::atom("b"))
        .expect("OR should accept two operands")
        .to_view(ViewMode::Infix)
        .expect("infix view should wrap long output");
    assert!(
        wrapped.contains('\n'),
        "long views should wrap at Alliance's line limit"
    );

    assert_eq!(
        Expression::Operation {
            operator: Operator::Not,
            operands: Vec::new(),
        }
        .to_view(ViewMode::Prefix),
        Err(ExpressionError::WrongArity {
            operator: Operator::Not,
            expected: 1,
            actual: 0,
        }),
        "malformed unary operations should return a typed arity error"
    );

    let nested_malformed = Expression::Operation {
        operator: Operator::Not,
        operands: Vec::new(),
    };
    let parent = Expression::Operation {
        operator: Operator::Or,
        operands: vec![Expression::atom("a"), nested_malformed],
    };
    for mode in [
        ViewMode::Prefix,
        ViewMode::Postfix,
        ViewMode::Infix,
        ViewMode::Vhdl,
    ] {
        assert_eq!(
            parent.to_view(mode),
            Err(ExpressionError::WrongArity {
                operator: Operator::Not,
                expected: 1,
                actual: 0,
            }),
            "nested unary formatting errors should propagate in {mode:?} mode"
        );
    }
}

#[test]
fn not_constructor_inverts_alliance_boolean_literals_and_wraps_other_atoms() {
    assert_eq!(Expression::one().logical_not(), Expression::zero());
    assert_eq!(Expression::zero().logical_not(), Expression::one());
    assert_eq!(
        Expression::atom("signal").logical_not(),
        Expression::unary(Operator::Not, Expression::atom("signal")).unwrap()
    );
}

#[test]
fn expression_metrics_match_alliance_recursive_query_semantics() {
    let x = Expression::atom("x");
    let y = Expression::atom("y");
    let inner = Expression::binary(Operator::And, x.clone(), y.clone()).unwrap();
    let expression = Expression::binary(Operator::Or, inner.clone(), x.clone()).unwrap();

    assert_eq!(x.depth(), 0);
    assert_eq!(x.length(), 1);
    assert_eq!(x.atom_count(), 1);
    assert_eq!(x.binary_operator_count(), 0);
    assert_eq!(expression.depth(), 2);
    assert_eq!(expression.length(), 2);
    assert_eq!(expression.atom_count(), 3);
    assert_eq!(expression.binary_operator_count(), 2);
    assert_eq!(expression.atom_occurrences("x"), 2);
    assert_eq!(expression.atom_occurrences("missing"), 0);
    assert_eq!(expression.operand(0), Some(&inner));
    assert_eq!(expression.operand(2), None);
}

#[test]
fn expression_support_queries_deduplicate_names_and_ignore_special_literals() {
    let expression = Expression::binary(
        Operator::Or,
        Expression::atom("first"),
        Expression::binary(
            Operator::And,
            Expression::atom("second"),
            Expression::binary(
                Operator::Or,
                Expression::atom("first"),
                Expression::binary(Operator::And, Expression::zero(), Expression::one()).unwrap(),
            )
            .unwrap(),
        )
        .unwrap(),
    )
    .unwrap();
    let expected = vec!["first".to_owned(), "second".to_owned()];

    assert_eq!(expression.support(SupportType::Chain), expected);
    assert_eq!(expression.support(SupportType::PType), expected);
    assert_eq!(
        expression.union_support(
            &["seed".to_owned(), "second".to_owned()],
            SupportType::Chain
        ),
        vec!["seed", "second", "first"]
    );
    assert_eq!(
        expression.union_support(
            &["seed".to_owned(), "second".to_owned()],
            SupportType::PType
        ),
        vec!["seed", "second", "first"]
    );

    let special_literals = Expression::binary(
        Operator::Or,
        Expression::dont_care(),
        Expression::tristate(),
    )
    .unwrap();
    assert_eq!(
        special_literals.support(SupportType::Chain),
        Vec::<String>::new()
    );
    assert_eq!(
        special_literals.support(SupportType::PType),
        Vec::<String>::new()
    );
}

#[test]
fn minimum_and_maximum_operand_queries_use_callback_order_and_keep_first_ties() {
    let first = Expression::atom("first");
    let second = Expression::atom("second");
    let deeper = Expression::unary(Operator::Not, Expression::atom("nested")).unwrap();
    let expression = Expression::binary(Operator::Or, first.clone(), deeper.clone()).unwrap();
    let reversed = Expression::binary(Operator::Or, deeper.clone(), first.clone()).unwrap();
    let ties = Expression::binary(Operator::And, first.clone(), second.clone()).unwrap();
    let visited = std::cell::RefCell::new(Vec::<String>::new());
    let mut depth = |operand: &Expression| {
        visited.borrow_mut().push(match operand {
            Expression::Atom(atom) => atom.clone(),
            Expression::Operation { .. } => "operation".to_owned(),
        });
        operand.depth() as i32
    };

    assert_eq!(expression.minimum_operand_by(&mut depth), Some(&first));
    assert_eq!(visited.borrow().as_slice(), ["first", "operation"]);
    visited.borrow_mut().clear();

    assert_eq!(reversed.minimum_operand_by(&mut depth), Some(&first));
    assert_eq!(visited.borrow().as_slice(), ["operation", "first"]);
    visited.borrow_mut().clear();

    assert_eq!(expression.maximum_operand_by(&mut depth), Some(&deeper));
    assert_eq!(visited.borrow().as_slice(), ["first", "operation"]);
    visited.borrow_mut().clear();

    assert_eq!(ties.minimum_operand_by(&mut depth), Some(&first));
    assert_eq!(ties.maximum_operand_by(&mut depth), Some(&first));
    assert_eq!(first.minimum_operand_by(&mut depth), None);
    assert_eq!(first.maximum_operand_by(&mut depth), None);
    assert_eq!(
        visited.borrow().as_slice(),
        ["first", "second", "first", "second"]
    );
}

#[test]
fn expression_recursive_queries_find_nested_operators_and_atoms() {
    let expression = Expression::binary(
        Operator::Or,
        Expression::binary(
            Operator::And,
            Expression::atom("left"),
            Expression::atom("right"),
        )
        .unwrap(),
        Expression::unary(Operator::Not, Expression::atom("flag")).unwrap(),
    )
    .unwrap();

    assert!(expression.contains_operator(Operator::Or));
    assert!(expression.contains_operator(Operator::And));
    assert!(expression.contains_operator(Operator::Not));
    assert!(!expression.contains_operator(Operator::Af));
    assert!(expression.contains_atom("right"));
    assert!(expression.contains_atom("flag"));
    assert!(!expression.contains_atom("absent"));
}

#[test]
fn operator_name_queries_match_alliance_names_and_lookup() {
    let operators = [
        (Operator::Or, "OR"),
        (Operator::And, "AND"),
        (Operator::Xor, "XOR"),
        (Operator::Not, "NOT"),
        (Operator::Nor, "NOR"),
        (Operator::Nand, "NAND"),
        (Operator::Nxor, "NXOR"),
        (Operator::Stable, "STABLE"),
        (Operator::Af, "AF"),
        (Operator::Ag, "AG"),
        (Operator::Ax, "AX"),
        (Operator::Au, "AU"),
        (Operator::Ef, "EF"),
        (Operator::Eg, "EG"),
        (Operator::Ex, "EX"),
        (Operator::Eu, "EU"),
    ];

    for (operator, upper_name) in operators {
        let lower_name = upper_name.to_ascii_lowercase();
        assert_eq!(operator.name(), lower_name);
        assert_eq!(operator.upper_name(), upper_name);
        assert_eq!(Operator::from_name(upper_name), Some(operator));
        assert_eq!(Operator::from_name(&lower_name), Some(operator));
    }

    assert_eq!(Operator::from_name("oR"), Some(Operator::Or));
    assert_eq!(Operator::from_name("unknown"), None);
}

#[test]
fn operator_not_mapping_matches_alliance_negation_table() {
    let mappings = [
        (Operator::Or, Some(Operator::Nor)),
        (Operator::And, Some(Operator::Nand)),
        (Operator::Xor, Some(Operator::Nxor)),
        (Operator::Not, None),
        (Operator::Nor, Some(Operator::Or)),
        (Operator::Nand, Some(Operator::And)),
        (Operator::Nxor, Some(Operator::Xor)),
        (Operator::Stable, None),
        (Operator::Af, None),
        (Operator::Ag, None),
        (Operator::Ax, None),
        (Operator::Au, None),
        (Operator::Ef, None),
        (Operator::Eg, None),
        (Operator::Ex, None),
        (Operator::Eu, None),
    ];

    for (operator, not_operator) in mappings {
        assert_eq!(operator.not_operator(), not_operator);
    }
}

#[test]
fn operator_classification_and_polarity_match_alliance_tables() {
    let operators = [
        (Operator::Or, false, true, Polarity::Positive),
        (Operator::And, false, true, Polarity::Positive),
        (Operator::Xor, false, true, Polarity::Positive),
        (Operator::Not, true, false, Polarity::Negative),
        (Operator::Nor, false, true, Polarity::Negative),
        (Operator::Nand, false, true, Polarity::Negative),
        (Operator::Nxor, false, true, Polarity::Negative),
        (Operator::Stable, true, false, Polarity::Positive),
        (Operator::Af, true, false, Polarity::Positive),
        (Operator::Ag, true, false, Polarity::Positive),
        (Operator::Ax, true, false, Polarity::Positive),
        (Operator::Au, false, true, Polarity::Positive),
        (Operator::Ef, true, false, Polarity::Positive),
        (Operator::Eg, true, false, Polarity::Positive),
        (Operator::Ex, true, false, Polarity::Positive),
        (Operator::Eu, false, true, Polarity::Positive),
    ];

    for (operator, unary, binary, polarity) in operators {
        assert_eq!(operator.is_unary(), unary);
        assert_eq!(operator.is_binary(), binary);
        assert_eq!(operator.polarity(), polarity);
    }
}

#[test]
fn expression_equality_and_similarity_match_alliance_structural_predicates() {
    let atom_a = Expression::atom("a");
    let atom_b = Expression::atom("b");
    let atom_c = Expression::atom("c");

    assert!(atom_a.is_equal_to(&atom_a));
    assert!(!atom_a.is_equal_to(&atom_b));
    assert!(atom_a.is_similar_to(&atom_b));

    let and_ab = Expression::binary(Operator::And, atom_a.clone(), atom_b.clone()).unwrap();
    let and_ab_copy = Expression::binary(Operator::And, atom_a.clone(), atom_b.clone()).unwrap();
    let and_ac = Expression::binary(Operator::And, atom_a.clone(), atom_c).unwrap();
    let or_ab = Expression::binary(Operator::Or, atom_a.clone(), atom_b).unwrap();

    assert!(and_ab.is_equal_to(&and_ab_copy));
    assert!(!and_ab.is_equal_to(&and_ac));
    assert!(and_ab.is_similar_to(&and_ab_copy));
    assert!(!and_ab.is_similar_to(&and_ac));
    assert!(!and_ab.is_similar_to(&or_ab));
    assert!(!atom_a.is_similar_to(&and_ab));
}

#[test]
fn expression_not_predicate_matches_alliance_unary_and_binary_complements() {
    let atom_a = Expression::atom("a");
    let atom_b = Expression::atom("b");
    let atom_c = Expression::atom("c");
    let not_a = Expression::unary(Operator::Not, atom_a.clone()).unwrap();

    assert!(atom_a.is_not_of(&not_a));
    assert!(not_a.is_not_of(&atom_a));
    assert!(!atom_a.is_not_of(&atom_b));

    let or_ab = Expression::binary(Operator::Or, atom_a.clone(), atom_b.clone()).unwrap();
    let nor_ab = Expression::binary(Operator::Nor, atom_a.clone(), atom_b.clone()).unwrap();
    let nor_ac = Expression::binary(Operator::Nor, atom_a, atom_c).unwrap();
    let and_ab =
        Expression::binary(Operator::And, Expression::atom("a"), Expression::atom("b")).unwrap();

    assert!(or_ab.is_not_of(&nor_ab));
    assert!(nor_ab.is_not_of(&or_ab));
    assert!(!or_ab.is_not_of(&nor_ac));
    assert!(!or_ab.is_not_of(&and_ab));
}

#[test]
fn expression_polarization_matches_alliance_operator_table() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let not_a = Expression::unary(Operator::Not, a.clone()).unwrap();
    let not_b = Expression::unary(Operator::Not, b.clone()).unwrap();
    let cases = [
        (
            Operator::Or,
            Polarity::Positive,
            Operator::Or,
            a.clone(),
            b.clone(),
        ),
        (
            Operator::Or,
            Polarity::Negative,
            Operator::And,
            not_a.clone(),
            not_b.clone(),
        ),
        (
            Operator::And,
            Polarity::Positive,
            Operator::And,
            a.clone(),
            b.clone(),
        ),
        (
            Operator::And,
            Polarity::Negative,
            Operator::Or,
            not_a.clone(),
            not_b.clone(),
        ),
        (
            Operator::Xor,
            Polarity::Positive,
            Operator::Xor,
            a.clone(),
            b.clone(),
        ),
        (
            Operator::Xor,
            Polarity::Negative,
            Operator::Nxor,
            a.clone(),
            b.clone(),
        ),
        (
            Operator::Nor,
            Polarity::Positive,
            Operator::And,
            not_a.clone(),
            not_b.clone(),
        ),
        (
            Operator::Nor,
            Polarity::Negative,
            Operator::Or,
            a.clone(),
            b.clone(),
        ),
        (
            Operator::Nand,
            Polarity::Positive,
            Operator::Or,
            not_a.clone(),
            not_b.clone(),
        ),
        (
            Operator::Nand,
            Polarity::Negative,
            Operator::And,
            a.clone(),
            b.clone(),
        ),
        (
            Operator::Nxor,
            Polarity::Positive,
            Operator::Nxor,
            a.clone(),
            b.clone(),
        ),
        (
            Operator::Nxor,
            Polarity::Negative,
            Operator::Xor,
            a.clone(),
            b.clone(),
        ),
    ];

    for (source_operator, polarity, result_operator, first, second) in cases {
        let source = Expression::binary(source_operator, a.clone(), b.clone())
            .expect("boolean operator should accept two operands");
        let expected = Expression::binary(result_operator, first, second)
            .expect("polarized boolean operator should accept two operands");
        assert_eq!(
            source.polarize(polarity),
            Ok(expected),
            "{source_operator:?} should polarize as {polarity:?}"
        );
    }

    assert_eq!(
        a.polarize(Polarity::Positive),
        Ok(Expression::atom("a")),
        "positive atom should remain unchanged"
    );
    assert_eq!(
        Expression::atom("a").polarize(Polarity::Negative),
        Ok(not_a),
        "negative atom should become a NOT expression"
    );
}

#[test]
fn expression_polarization_reports_each_boolean_operator_for_wrong_arity() {
    for operator in [
        Operator::Or,
        Operator::And,
        Operator::Xor,
        Operator::Nor,
        Operator::Nand,
        Operator::Nxor,
    ] {
        let malformed = Expression::Operation {
            operator,
            operands: Vec::new(),
        };
        assert_eq!(
            malformed.polarize(Polarity::Positive),
            Err(ExpressionError::WrongArity {
                operator,
                expected: 2,
                actual: 0,
            }),
            "malformed {operator:?} should report its own arity"
        );
    }
}

#[test]
fn expression_polarization_handles_unary_operators_and_errors() {
    let a = Expression::atom("a");
    let not_a = Expression::unary(Operator::Not, a.clone()).unwrap();
    let stable_a = Expression::unary(Operator::Stable, a.clone()).unwrap();

    assert_eq!(
        not_a.polarize(Polarity::Positive),
        Ok(not_a.clone()),
        "positive NOT should invert the requested polarity of its operand"
    );
    assert_eq!(
        not_a.polarize(Polarity::Negative),
        Ok(a.clone()),
        "negative NOT should cancel the negation"
    );
    assert_eq!(
        stable_a.polarize(Polarity::Positive),
        Ok(stable_a.clone()),
        "positive unary temporal operator should keep its operator"
    );
    assert_eq!(
        stable_a.polarize(Polarity::Negative),
        Ok(Expression::unary(Operator::Not, stable_a).unwrap()),
        "negative unary temporal operator should be wrapped in NOT"
    );

    let malformed_not = Expression::Operation {
        operator: Operator::Not,
        operands: Vec::new(),
    };
    assert_eq!(
        malformed_not.polarize(Polarity::Positive),
        Err(ExpressionError::WrongArity {
            operator: Operator::Not,
            expected: 1,
            actual: 0,
        }),
        "malformed unary operator should report its arity"
    );

    let temporal_binary = Expression::binary(Operator::Au, a.clone(), Expression::atom("b"))
        .expect("AU should accept two operands");
    assert_eq!(
        temporal_binary.polarize(Polarity::Positive),
        Err(ExpressionError::UnsupportedPolarityOperator {
            operator: Operator::Au,
        }),
        "binary temporal operators without an upstream mapping should be rejected"
    );

    let nested_temporal = Expression::unary(Operator::Stable, temporal_binary.clone()).unwrap();
    assert_eq!(
        nested_temporal.polarize(Polarity::Positive),
        Err(ExpressionError::UnsupportedPolarityOperator {
            operator: Operator::Au,
        }),
        "unary polarization should propagate unsupported child operators"
    );

    for (malformed, operator, expected, actual) in [
        (
            Expression::Operation {
                operator: Operator::Stable,
                operands: Vec::new(),
            },
            Operator::Stable,
            1,
            0,
        ),
        (
            Expression::Operation {
                operator: Operator::Au,
                operands: vec![a.clone()],
            },
            Operator::Au,
            2,
            1,
        ),
        (
            Expression::Operation {
                operator: Operator::Or,
                operands: vec![a.clone()],
            },
            Operator::Or,
            2,
            1,
        ),
    ] {
        assert_eq!(
            malformed.polarize(Polarity::Positive),
            Err(ExpressionError::WrongArity {
                operator,
                expected,
                actual,
            }),
            "malformed {operator:?} polarization should report its arity"
        );
    }

    let nested_temporal =
        Expression::binary(Operator::Or, temporal_binary, Expression::atom("c")).unwrap();
    assert_eq!(
        nested_temporal.polarize(Polarity::Positive),
        Err(ExpressionError::UnsupportedPolarityOperator {
            operator: Operator::Au,
        }),
        "binary polarization should propagate unsupported child operators"
    );
}

#[test]
fn expression_simplify_folds_boolean_literals_like_alliance() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");

    // Identity folding: x OR 0 -> x, x AND 1 -> x, x XOR 0 -> x.
    assert_eq!(
        Expression::binary(Operator::Or, a.clone(), Expression::zero())
            .unwrap()
            .simplify(),
        Ok(a.clone()),
        "OR with zero keeps the other operand"
    );
    assert_eq!(
        Expression::binary(Operator::And, a.clone(), Expression::one())
            .unwrap()
            .simplify(),
        Ok(a.clone()),
        "AND with one keeps the other operand"
    );
    assert_eq!(
        Expression::binary(Operator::Xor, a.clone(), Expression::zero())
            .unwrap()
            .simplify(),
        Ok(a.clone()),
        "XOR with zero keeps the other operand"
    );

    // Absorbing folding: x OR 1 -> 1, x AND 0 -> 0.
    assert_eq!(
        Expression::binary(Operator::Or, a.clone(), Expression::one())
            .unwrap()
            .simplify(),
        Ok(Expression::one()),
        "OR with one collapses to one"
    );
    assert_eq!(
        Expression::binary(Operator::And, a.clone(), Expression::zero())
            .unwrap()
            .simplify(),
        Ok(Expression::zero()),
        "AND with zero collapses to zero"
    );

    // XOR with one negates the other operand.
    assert_eq!(
        Expression::binary(Operator::Xor, a.clone(), Expression::one())
            .unwrap()
            .simplify(),
        Ok(Expression::unary(Operator::Not, a.clone()).unwrap()),
        "XOR with one negates the operand"
    );

    // N-ary folding: OR(0, 0, a) -> a, OR(0, 1) -> 1 (short-circuit collapse).
    let nested_or = Expression::Operation {
        operator: Operator::Or,
        operands: vec![Expression::zero(), Expression::zero(), a.clone()],
    };
    assert_eq!(
        nested_or.simplify(),
        Ok(a.clone()),
        "OR drops all zero operands"
    );
    assert_eq!(
        Expression::Operation {
            operator: Operator::Or,
            operands: vec![Expression::zero(), Expression::one()],
        }
        .simplify(),
        Ok(Expression::one()),
        "OR collapses to one at the first absorbing literal"
    );
    assert_eq!(
        Expression::Operation {
            operator: Operator::Or,
            operands: vec![Expression::zero(), Expression::zero()],
        }
        .simplify(),
        Ok(Expression::zero()),
        "empty OR after dropping all operands collapses to zero"
    );

    // Empty AND collapses to one.
    assert_eq!(
        Expression::Operation {
            operator: Operator::And,
            operands: Vec::new(),
        }
        .simplify(),
        Ok(Expression::one()),
        "empty AND collapses to one"
    );

    // N-ary XOR toggling parity: XOR(1, 1) -> 0, XOR(1, 1, 1) -> 1.
    assert_eq!(
        Expression::Operation {
            operator: Operator::Xor,
            operands: vec![Expression::one(), Expression::one()],
        }
        .simplify(),
        Ok(Expression::zero()),
        "XOR(1, 1) collapses to zero"
    );
    assert_eq!(
        Expression::Operation {
            operator: Operator::Xor,
            operands: vec![Expression::one(), Expression::one(), Expression::one()],
        }
        .simplify(),
        Ok(Expression::one()),
        "XOR(1, 1, 1) collapses to one"
    );

    // Nested simplification: OR(a, AND(b, 1)) -> OR(a, b).
    let nested = Expression::binary(
        Operator::Or,
        a.clone(),
        Expression::binary(Operator::And, b.clone(), Expression::one()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        nested.simplify(),
        Ok(Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap()),
        "simplification recurses into nested operands"
    );
}

#[test]
fn expression_simplify_applies_de_morgan_and_double_negation_like_alliance() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");

    // Negative operators retain their meaning when no literal folding applies.
    assert_eq!(
        Expression::binary(Operator::Nor, a.clone(), b.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::binary(Operator::Nor, a.clone(), b.clone()).unwrap()),
        "NOR must not lose its negation"
    );
    assert_eq!(
        Expression::binary(Operator::Nand, a.clone(), b.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::binary(Operator::Nand, a.clone(), b.clone()).unwrap()),
        "NAND must not lose its negation"
    );
    assert_eq!(
        Expression::binary(Operator::Nxor, a.clone(), b.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::binary(Operator::Nxor, a.clone(), b.clone()).unwrap()),
        "NXOR must not lose its negation"
    );
    assert_eq!(
        Expression::binary(Operator::Nor, Expression::zero(), a.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::unary(Operator::Not, a.clone()).unwrap()),
        "NOR with zero reduces to NOT of the remaining operand"
    );
    assert_eq!(
        Expression::binary(Operator::Nand, Expression::one(), a.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::unary(Operator::Not, a.clone()).unwrap()),
        "NAND with one reduces to NOT of the remaining operand"
    );
    assert_eq!(
        Expression::binary(Operator::Nxor, a.clone(), Expression::zero())
            .unwrap()
            .simplify(),
        Ok(Expression::unary(Operator::Not, a.clone()).unwrap()),
        "NXOR with zero reduces to NOT of the remaining operand"
    );

    // NOT(NOT(a)) -> a.
    let double_not = Expression::unary(
        Operator::Not,
        Expression::unary(Operator::Not, a.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        double_not.simplify(),
        Ok(a.clone()),
        "double negation is removed"
    );

    // NOT(OR(a, b)) -> NOR(a, b).
    let or_ab = Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap();
    assert_eq!(
        Expression::unary(Operator::Not, or_ab.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::binary(Operator::Nor, a.clone(), b.clone()).unwrap()),
        "NOT of OR becomes NOR"
    );

    // NOT(OR(0, a)) -> NOT(a): inner OR collapses first.
    assert_eq!(
        Expression::unary(
            Operator::Not,
            Expression::binary(Operator::Or, Expression::zero(), a.clone()).unwrap(),
        )
        .unwrap()
        .simplify(),
        Ok(Expression::unary(Operator::Not, a.clone()).unwrap()),
        "NOT of OR(0, a) becomes NOT(a)"
    );

    // Negative operator with absorbing literal: NOR(1, a) -> 0.
    assert_eq!(
        Expression::binary(Operator::Nor, Expression::one(), a.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::zero()),
        "NOR with one collapses to zero"
    );

    // Negative operator with identity literal: NAND(0, a) -> 1.
    assert_eq!(
        Expression::binary(Operator::Nand, Expression::zero(), a.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::one()),
        "NAND with zero collapses to one"
    );

    // NXOR(1, 1) -> 1.
    assert_eq!(
        Expression::binary(Operator::Nxor, Expression::one(), Expression::one())
            .unwrap()
            .simplify(),
        Ok(Expression::one()),
        "NXOR(1, 1) collapses to one"
    );
}

#[test]
fn expression_simplify_preserves_unary_and_temporal_operators() {
    let a = Expression::atom("a");

    assert_eq!(
        Expression::unary(Operator::Stable, a.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::unary(Operator::Stable, a.clone()).unwrap()),
        "unary operators keep their operator and simplified operand"
    );
    assert_eq!(
        Expression::unary(Operator::Not, Expression::zero())
            .unwrap()
            .simplify(),
        Ok(Expression::one()),
        "NOT of zero becomes one"
    );
    assert_eq!(
        Expression::unary(Operator::Not, Expression::one())
            .unwrap()
            .simplify(),
        Ok(Expression::zero()),
        "NOT of one becomes zero"
    );

    // Temporal binary operators have no folding table; operands are simplified in place.
    let au_ab = Expression::binary(Operator::Au, a.clone(), Expression::atom("b")).unwrap();
    assert_eq!(
        au_ab.simplify(),
        Ok(au_ab.clone()),
        "AU keeps its operator and operands"
    );
    assert_eq!(
        Expression::binary(Operator::Eu, Expression::one(), Expression::zero())
            .unwrap()
            .simplify(),
        Ok(Expression::binary(Operator::Eu, Expression::one(), Expression::zero()).unwrap()),
        "EU keeps literal operands"
    );
}

#[test]
fn expression_simplify_reports_malformed_arity() {
    let malformed_not = Expression::Operation {
        operator: Operator::Not,
        operands: Vec::new(),
    };
    assert_eq!(
        malformed_not.simplify(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Not,
            expected: 1,
            actual: 0,
        }),
        "malformed NOT reports its arity"
    );

    let malformed_stable = Expression::Operation {
        operator: Operator::Stable,
        operands: Vec::new(),
    };
    assert_eq!(
        malformed_stable.simplify(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Stable,
            expected: 1,
            actual: 0,
        }),
        "malformed unary operator reports its arity"
    );

    let empty_au = Expression::Operation {
        operator: Operator::Au,
        operands: Vec::new(),
    };
    assert_eq!(
        empty_au.simplify(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Au,
            expected: 2,
            actual: 0,
        }),
        "empty binary temporal operator reports its arity"
    );

    let malformed_nested = Expression::Operation {
        operator: Operator::Or,
        operands: vec![malformed_not],
    };
    assert_eq!(
        malformed_nested.simplify(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Not,
            expected: 1,
            actual: 0,
        }),
        "recursive simplification propagates child arity failures"
    );
}

#[test]
fn expression_normalize_ctl_expands_alliance_temporal_operators() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let not_a = a.clone().logical_not();
    let not_b = b.clone().logical_not();
    let normalized_ax = Expression::unary(Operator::Ex, not_a.clone())
        .unwrap()
        .logical_not();

    assert_eq!(
        Expression::unary(Operator::Ax, a.clone())
            .unwrap()
            .normalize_ctl(),
        Ok(normalized_ax.clone()),
        "AX(f) becomes NOT EX NOT(f)"
    );
    assert_eq!(
        Expression::unary(Operator::Ef, a.clone())
            .unwrap()
            .normalize_ctl(),
        Ok(Expression::binary(Operator::Eu, Expression::one(), a.clone()).unwrap()),
        "EF(f) becomes EU(1, f)"
    );
    assert_eq!(
        Expression::unary(Operator::Af, a.clone())
            .unwrap()
            .normalize_ctl(),
        Ok(Expression::unary(Operator::Eg, not_a.clone())
            .unwrap()
            .logical_not()),
        "AF(f) becomes NOT EG NOT(f)"
    );
    assert_eq!(
        Expression::unary(Operator::Ag, a.clone())
            .unwrap()
            .normalize_ctl(),
        Ok(Expression::binary(Operator::Eu, Expression::one(), not_a)
            .unwrap()
            .logical_not()),
        "AG(f) becomes NOT EU(1, NOT(f))"
    );

    let not_until = Expression::binary(
        Operator::Eu,
        not_b.clone(),
        Expression::binary(Operator::And, a.clone().logical_not(), not_b.clone()).unwrap(),
    )
    .unwrap()
    .logical_not();
    let not_globally = Expression::unary(Operator::Eg, not_b)
        .unwrap()
        .logical_not();
    assert_eq!(
        Expression::binary(Operator::Au, a.clone(), b.clone())
            .unwrap()
            .normalize_ctl(),
        Ok(Expression::binary(Operator::And, not_until, not_globally).unwrap()),
        "AU(f, g) becomes NOT EU(NOT(g), AND(NOT(f), NOT(g))) AND NOT EG NOT(g)"
    );
}

#[test]
fn expression_normalize_ctl_recurses_and_preserves_other_operators() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let nested = Expression::binary(
        Operator::Or,
        Expression::unary(Operator::Ax, a.clone()).unwrap(),
        Expression::unary(Operator::Ex, b.clone()).unwrap(),
    )
    .unwrap();
    let normalized_ax = Expression::unary(Operator::Ex, a.logical_not())
        .unwrap()
        .logical_not();
    let expected = Expression::binary(
        Operator::Or,
        normalized_ax,
        Expression::unary(Operator::Ex, b).unwrap(),
    )
    .unwrap();

    assert_eq!(nested.normalize_ctl(), Ok(expected));
}

#[test]
fn expression_simplify_ctl_applies_common_temporal_identities() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let ag_a = Expression::unary(Operator::Ag, a.clone()).unwrap();
    let eg_a = Expression::unary(Operator::Eg, a.clone()).unwrap();
    let ef_a = Expression::unary(Operator::Ef, a.clone()).unwrap();
    let af_a = Expression::unary(Operator::Af, a.clone()).unwrap();

    assert_eq!(
        Expression::unary(Operator::Ag, ag_a.clone())
            .unwrap()
            .simplify_ctl(),
        Ok(ag_a.clone()),
        "AG(AG(f)) collapses to AG(f)"
    );
    assert_eq!(
        Expression::unary(Operator::Ag, eg_a)
            .unwrap()
            .simplify_ctl(),
        Ok(ag_a.clone()),
        "AG(EG(f)) collapses to AG(f)"
    );
    assert_eq!(
        Expression::unary(Operator::Ef, af_a)
            .unwrap()
            .simplify_ctl(),
        Ok(ef_a.clone()),
        "EF(AF(f)) collapses to EF(f)"
    );
    let nested_af =
        Expression::unary(Operator::Af, a.clone()).expect("AF should accept one operand");
    let unmatched_temporal_nesting =
        Expression::unary(Operator::Ag, nested_af).expect("AG should accept one operand");
    assert_eq!(
        unmatched_temporal_nesting.simplify_ctl(),
        Ok(unmatched_temporal_nesting),
        "AG(AF(f)) should remain unchanged because its temporal identity does not match"
    );

    let combined_ag = Expression::binary(
        Operator::And,
        Expression::unary(Operator::Ag, a.clone()).unwrap(),
        Expression::unary(Operator::Ag, b.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        combined_ag.simplify_ctl(),
        Ok(Expression::unary(
            Operator::Ag,
            Expression::binary(Operator::And, a.clone(), b.clone()).unwrap(),
        )
        .unwrap()),
        "AND(AG(f), AG(g)) becomes AG(AND(f, g))"
    );

    let combined_ef = Expression::binary(
        Operator::Or,
        Expression::unary(Operator::Ef, a.clone()).unwrap(),
        Expression::unary(Operator::Ef, b.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        combined_ef.simplify_ctl(),
        Ok(Expression::unary(
            Operator::Ef,
            Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap(),
        )
        .unwrap()),
        "OR(EF(f), EF(g)) becomes EF(OR(f, g))"
    );

    let nested_until = Expression::binary(
        Operator::Au,
        a.clone(),
        Expression::binary(Operator::Au, a.clone(), b.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        nested_until.simplify_ctl(),
        Ok(Expression::binary(Operator::Au, a, b).unwrap()),
        "AU(f, AU(f, g)) collapses to AU(f, g)"
    );
}

#[test]
fn expression_simplify_ctl_reports_malformed_temporal_arity_recursively() {
    let malformed = Expression::Operation {
        operator: Operator::Or,
        operands: vec![Expression::Operation {
            operator: Operator::Ax,
            operands: Vec::new(),
        }],
    };
    assert_eq!(
        malformed.simplify_ctl(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Ax,
            expected: 1,
            actual: 0,
        }),
        "malformed temporal children propagate their arity error"
    );

    let malformed_until = Expression::Operation {
        operator: Operator::Au,
        operands: vec![Expression::atom("a")],
    };
    assert_eq!(
        malformed_until.simplify_ctl(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Au,
            expected: 2,
            actual: 1,
        }),
        "malformed AU reports its arity"
    );
}

#[test]
fn expression_normalize_ctl_reports_malformed_temporal_arity() {
    for (operator, operands, expected) in [
        (
            Operator::Af,
            Vec::new(),
            ExpressionError::WrongArity {
                operator: Operator::Af,
                expected: 1,
                actual: 0,
            },
        ),
        (
            Operator::Au,
            vec![Expression::atom("a")],
            ExpressionError::WrongArity {
                operator: Operator::Au,
                expected: 2,
                actual: 1,
            },
        ),
    ] {
        assert_eq!(
            Expression::Operation { operator, operands }.normalize_ctl(),
            Err(expected),
            "malformed {operator:?} reports its arity"
        );
    }

    let malformed_nested = Expression::Operation {
        operator: Operator::Or,
        operands: vec![Expression::Operation {
            operator: Operator::Ax,
            operands: Vec::new(),
        }],
    };
    assert_eq!(
        malformed_nested.normalize_ctl(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Ax,
            expected: 1,
            actual: 0,
        }),
        "recursive normalization propagates nested arity failures"
    );
}

#[test]
fn expression_simplify_keeps_non_literal_atoms() {
    let a = Expression::atom("a");
    let dc = Expression::dont_care();
    let z = Expression::tristate();

    assert_eq!(
        Expression::binary(Operator::Or, a.clone(), dc.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::binary(Operator::Or, a.clone(), dc.clone()).unwrap()),
        "don't-care atoms are kept"
    );
    assert_eq!(
        Expression::binary(Operator::Or, a.clone(), z.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::binary(Operator::Or, a.clone(), z.clone()).unwrap()),
        "tristate atoms are kept"
    );
    assert_eq!(
        Expression::binary(Operator::Or, dc.clone(), z.clone())
            .unwrap()
            .simplify(),
        Ok(Expression::binary(Operator::Or, dc.clone(), z.clone()).unwrap()),
        "special atoms without literals are kept"
    );
}

#[test]
fn expression_develop_xor_expands_xor_and_nxor_like_alliance() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");

    assert_eq!(
        a.develop_xor(),
        Ok(a.clone()),
        "atoms develop to themselves"
    );

    let not_a = Expression::unary(Operator::Not, a.clone()).unwrap();
    let not_b = Expression::unary(Operator::Not, b.clone()).unwrap();
    let expected_xor = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::And, not_a.clone(), b.clone()).unwrap(),
        Expression::binary(Operator::And, a.clone(), not_b.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        Expression::binary(Operator::Xor, a.clone(), b.clone())
            .unwrap()
            .develop_xor(),
        Ok(expected_xor),
        "XOR develops into its OR/AND expansion"
    );

    let expected_nxor = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::And, not_a.clone(), not_b.clone()).unwrap(),
        Expression::binary(Operator::And, a.clone(), b.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        Expression::binary(Operator::Nxor, a.clone(), b.clone())
            .unwrap()
            .develop_xor(),
        Ok(expected_nxor),
        "NXOR develops into its OR/AND expansion"
    );

    let not_a_second = Expression::unary(Operator::Not, a.clone()).unwrap();
    assert_eq!(
        Expression::xor_binary(Operator::Xor, Expression::zero(), a.clone())
            .unwrap()
            .develop_xor(),
        Ok(Expression::binary(
            Operator::Or,
            Expression::binary(Operator::And, Expression::one(), a.clone()).unwrap(),
            Expression::binary(Operator::And, Expression::zero(), not_a_second).unwrap(),
        )
        .unwrap()),
        "literal operands fold during development instead of gaining NOT wrappers"
    );
}

#[test]
fn expression_develop_xor_folds_left_and_rebuilds_other_operators() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let c = Expression::atom("c");

    let not_a = Expression::unary(Operator::Not, a.clone()).unwrap();
    let not_b = Expression::unary(Operator::Not, b.clone()).unwrap();
    let and_left = Expression::binary(Operator::And, not_a, b.clone()).unwrap();
    let and_right = Expression::binary(Operator::And, a.clone(), not_b).unwrap();
    let developed_pair =
        Expression::binary(Operator::Or, and_left.clone(), and_right.clone()).unwrap();

    let not_pair = Expression::binary(Operator::Nor, and_left, and_right).unwrap();
    let not_c = Expression::unary(Operator::Not, c.clone()).unwrap();
    let expected_fold = Expression::binary(
        Operator::Or,
        Expression::binary(Operator::And, not_pair, c.clone()).unwrap(),
        Expression::binary(Operator::And, developed_pair.clone(), not_c).unwrap(),
    )
    .unwrap();

    let three = Expression::Operation {
        operator: Operator::Xor,
        operands: vec![a.clone(), b.clone(), c.clone()],
    };
    assert_eq!(
        three.develop_xor(),
        Ok(expected_fold.clone()),
        "three-operand XOR folds left-associatively"
    );

    let nested = Expression::binary(Operator::Xor, developed_pair.clone(), c.clone()).unwrap();
    assert_eq!(
        nested.develop_xor(),
        Ok(expected_fold.clone()),
        "nested XOR develops its operands before folding"
    );

    let plain = Expression::binary(Operator::Or, developed_pair.clone(), c.clone()).unwrap();
    assert_eq!(
        plain.develop_xor(),
        Ok(plain.clone()),
        "operators without XOR rebuild through their developed operands"
    );

    let nested_in_or = Expression::binary(
        Operator::Or,
        Expression::xor_binary(Operator::Xor, a.clone(), b.clone()).unwrap(),
        c.clone(),
    )
    .unwrap();
    assert_eq!(
        nested_in_or.develop_xor(),
        Ok(Expression::binary(Operator::Or, developed_pair, c.clone()).unwrap()),
        "XOR nested under another operator is developed in place"
    );
}

#[test]
fn expression_develop_xor_reports_insufficient_xor_operands() {
    let single = Expression::Operation {
        operator: Operator::Xor,
        operands: vec![Expression::atom("a")],
    };
    assert_eq!(
        single.develop_xor(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Xor,
            expected: 2,
            actual: 1,
        }),
        "XOR with one operand reports its arity"
    );

    let empty = Expression::Operation {
        operator: Operator::Nxor,
        operands: Vec::new(),
    };
    assert_eq!(
        empty.develop_xor(),
        Err(ExpressionError::WrongArity {
            operator: Operator::Nxor,
            expected: 2,
            actual: 0,
        }),
        "NXOR with no operands reports its arity"
    );

    let malformed_operand = Expression::Operation {
        operator: Operator::Xor,
        operands: vec![Expression::atom("nested")],
    };
    for malformed in [
        Expression::Operation {
            operator: Operator::Xor,
            operands: vec![malformed_operand.clone(), Expression::atom("b")],
        },
        Expression::Operation {
            operator: Operator::Xor,
            operands: vec![Expression::atom("a"), malformed_operand.clone()],
        },
        Expression::Operation {
            operator: Operator::Or,
            operands: vec![malformed_operand],
        },
    ] {
        assert_eq!(
            malformed.develop_xor(),
            Err(ExpressionError::WrongArity {
                operator: Operator::Xor,
                expected: 2,
                actual: 1,
            }),
            "nested malformed XOR errors should propagate through development"
        );
    }
}

#[test]
fn expression_unflatten_nests_positive_binary_operators() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let c = Expression::atom("c");
    let d = Expression::atom("d");

    assert_eq!(
        Expression::Operation {
            operator: Operator::Or,
            operands: vec![a.clone(), b.clone(), c.clone()],
        }
        .unflatten(),
        Expression::binary(
            Operator::Or,
            a.clone(),
            Expression::binary(Operator::Or, b.clone(), c.clone()).unwrap(),
        )
        .unwrap(),
        "three-operand OR nests its tail"
    );

    assert_eq!(
        Expression::Operation {
            operator: Operator::Or,
            operands: vec![a.clone(), b.clone(), c.clone(), d.clone()],
        }
        .unflatten(),
        Expression::binary(
            Operator::Or,
            a.clone(),
            Expression::binary(
                Operator::Or,
                b.clone(),
                Expression::binary(Operator::Or, c.clone(), d.clone()).unwrap(),
            )
            .unwrap(),
        )
        .unwrap(),
        "four-operand OR nests right-associatively"
    );

    assert_eq!(
        Expression::Operation {
            operator: Operator::And,
            operands: vec![a.clone(), b.clone(), c.clone()],
        }
        .unflatten(),
        Expression::binary(
            Operator::And,
            a.clone(),
            Expression::binary(Operator::And, b.clone(), c.clone()).unwrap(),
        )
        .unwrap(),
        "AND nests like OR"
    );

    assert_eq!(
        Expression::Operation {
            operator: Operator::Au,
            operands: vec![a.clone(), b.clone(), c.clone()],
        }
        .unflatten(),
        Expression::binary(
            Operator::Au,
            a.clone(),
            Expression::binary(Operator::Au, b.clone(), c.clone()).unwrap(),
        )
        .unwrap(),
        "temporal binary operators nest like boolean ones"
    );

    let two = Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap();
    assert_eq!(two.unflatten(), two, "two operands stay unchanged");

    let single = Expression::Operation {
        operator: Operator::Or,
        operands: vec![a.clone()],
    };
    assert_eq!(
        single.unflatten(),
        single,
        "a single operand stays unchanged"
    );

    let malformed_not = Expression::Operation {
        operator: Operator::Not,
        operands: vec![a.clone(), b.clone(), c.clone()],
    };
    assert_eq!(
        malformed_not.unflatten(),
        malformed_not,
        "unary operators keep their operands unchanged"
    );

    let nested = Expression::binary(
        Operator::Or,
        a.clone(),
        Expression::Operation {
            operator: Operator::Or,
            operands: vec![b.clone(), c.clone(), d.clone()],
        },
    )
    .unwrap();
    assert_eq!(
        nested.unflatten(),
        Expression::binary(
            Operator::Or,
            a.clone(),
            Expression::binary(
                Operator::Or,
                b.clone(),
                Expression::binary(Operator::Or, c.clone(), d.clone()).unwrap(),
            )
            .unwrap(),
        )
        .unwrap(),
        "unflattening recurses into operands"
    );
}

#[test]
fn expression_unflatten_wraps_negative_binary_operators_in_not() {
    let a = Expression::atom("a");
    let b = Expression::atom("b");
    let c = Expression::atom("c");

    let expected_not_of = |operator: Operator, a: &Expression, b: &Expression, c: &Expression| {
        Expression::unary(
            Operator::Not,
            Expression::binary(
                operator,
                a.clone(),
                Expression::binary(operator, b.clone(), c.clone()).unwrap(),
            )
            .unwrap(),
        )
        .unwrap()
    };

    assert_eq!(
        Expression::Operation {
            operator: Operator::Nor,
            operands: vec![a.clone(), b.clone(), c.clone()],
        }
        .unflatten(),
        expected_not_of(Operator::Or, &a, &b, &c),
        "NOR unflattens to NOT of OR, whose operands still nest"
    );

    assert_eq!(
        Expression::Operation {
            operator: Operator::Nand,
            operands: vec![a.clone(), b.clone(), c.clone()],
        }
        .unflatten(),
        expected_not_of(Operator::And, &a, &b, &c),
        "NAND unflattens to NOT of AND"
    );

    assert_eq!(
        Expression::Operation {
            operator: Operator::Nxor,
            operands: vec![a.clone(), b.clone(), c.clone()],
        }
        .unflatten(),
        expected_not_of(Operator::Xor, &a, &b, &c),
        "NXOR unflattens to NOT of XOR"
    );
}
