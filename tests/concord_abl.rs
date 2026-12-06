use maelstrom_concord::concord::abl::{
    Expression, ExpressionError, Operator, Polarity, SupportType, ViewMode,
};

#[test]
fn operators_match_alliance_codes_and_arities() {
    let operators = [
        (Operator::Or, 0, Some(2)),
        (Operator::And, 1, Some(2)),
        (Operator::Xor, 2, Some(2)),
        (Operator::Not, 3, Some(1)),
        (Operator::Nor, 4, Some(2)),
        (Operator::Nand, 5, Some(2)),
        (Operator::Nxor, 6, Some(2)),
        (Operator::Stable, 7, Some(1)),
        (Operator::Af, 8, Some(1)),
        (Operator::Ag, 9, Some(1)),
        (Operator::Ax, 10, Some(1)),
        (Operator::Au, 11, Some(2)),
        (Operator::Ef, 12, Some(1)),
        (Operator::Eg, 13, Some(1)),
        (Operator::Ex, 14, Some(1)),
        (Operator::Eu, 15, Some(2)),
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
    let substituted = expr.substitute("a", &replacement).unwrap();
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
    let expr = Expression::binary(Operator::Or, a.clone(), b.clone()).unwrap();
    assert_eq!(expr.to_infix(), "or (a , b)");
    let unary = Expression::unary(Operator::Not, a.clone()).unwrap();
    assert_eq!(unary.to_infix(), "not (a)");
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
