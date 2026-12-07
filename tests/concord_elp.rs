use maelstrom_concord::concord::elp::{
    CAPACITANCE_PARAMETER_COUNT, CapacitanceParameter, DEFAULT_LANGUAGE, DEFAULT_MODEL,
    GENERAL_PARAMETER_COUNT, GeneralParameter, Language, MODEL_PARAMETER_COUNT, ModelParameter,
    SHRINK_PARAMETER_COUNT, ShrinkParameter, SimulatorModel, TRANSISTOR_COUNT,
    TechnologyParameters, TransistorType, VOLTAGE_PARAMETER_COUNT, VoltageParameter,
};

const TRANSISTORS: [TransistorType; TRANSISTOR_COUNT] = [
    TransistorType::Nmos,
    TransistorType::Pmos,
    TransistorType::Emes,
    TransistorType::Dmes,
];
const SHRINK_PARAMETERS: [ShrinkParameter; SHRINK_PARAMETER_COUNT] = [
    ShrinkParameter::LengthMultiplier,
    ShrinkParameter::WidthMultiplier,
    ShrinkParameter::NmosLengthReduction,
    ShrinkParameter::NmosWidthReduction,
    ShrinkParameter::PmosLengthReduction,
    ShrinkParameter::PmosWidthReduction,
    ShrinkParameter::EmesLengthReduction,
    ShrinkParameter::EmesWidthReduction,
    ShrinkParameter::DmesLengthReduction,
    ShrinkParameter::DmesWidthReduction,
];
const MODEL_PARAMETERS: [ModelParameter; MODEL_PARAMETER_COUNT] = [
    ModelParameter::ThresholdVoltage,
    ModelParameter::CoefficientA,
    ModelParameter::CoefficientB,
    ModelParameter::LinearResistance,
];
const VOLTAGE_PARAMETERS: [VoltageParameter; VOLTAGE_PARAMETER_COUNT] = [
    VoltageParameter::SupplyMaximum,
    VoltageParameter::DegradedHigh,
    VoltageParameter::DegradedLow,
    VoltageParameter::PropagationThreshold,
];
const CAPACITANCE_PARAMETERS: [CapacitanceParameter; CAPACITANCE_PARAMETER_COUNT] = [
    CapacitanceParameter::GateArea,
    CapacitanceParameter::GatePerimeter,
    CapacitanceParameter::DrainArea,
    CapacitanceParameter::DrainPerimeter,
    CapacitanceParameter::DrainWidth,
    CapacitanceParameter::SourceArea,
    CapacitanceParameter::SourcePerimeter,
    CapacitanceParameter::SourceWidth,
    CapacitanceParameter::GateDrain,
    CapacitanceParameter::GateSource,
];
const GENERAL_PARAMETERS: [GeneralParameter; GENERAL_PARAMETER_COUNT] = [
    GeneralParameter::CapacitanceMethod,
    GeneralParameter::Temperature,
    GeneralParameter::InputSlope,
];

#[test]
fn public_indices_match_alliance_table_layout() {
    for (expected_index, transistor) in TRANSISTORS.into_iter().enumerate() {
        assert_eq!(transistor.index(), expected_index);
    }
    for (expected_index, parameter) in SHRINK_PARAMETERS.into_iter().enumerate() {
        assert_eq!(parameter.index(), expected_index);
    }
    for (expected_index, parameter) in MODEL_PARAMETERS.into_iter().enumerate() {
        assert_eq!(parameter.index(), expected_index);
    }
    for (expected_index, parameter) in VOLTAGE_PARAMETERS.into_iter().enumerate() {
        assert_eq!(parameter.index(), expected_index);
    }
    for (expected_index, parameter) in CAPACITANCE_PARAMETERS.into_iter().enumerate() {
        assert_eq!(parameter.index(), expected_index);
    }
    for (expected_index, parameter) in GENERAL_PARAMETERS.into_iter().enumerate() {
        assert_eq!(parameter.index(), expected_index);
    }

    assert_eq!(TRANSISTOR_COUNT, 4);
    assert_eq!(SHRINK_PARAMETER_COUNT, 10);
    assert_eq!(MODEL_PARAMETER_COUNT, 4);
    assert_eq!(VOLTAGE_PARAMETER_COUNT, 4);
    assert_eq!(GENERAL_PARAMETER_COUNT, 3);
}

#[test]
fn default_numeric_tables_match_upstream_global_initializers() {
    let parameters = TechnologyParameters::default();

    for (parameter_index, parameter) in SHRINK_PARAMETERS.into_iter().enumerate() {
        let expected_value = if parameter_index < 2 { 1.0 } else { 0.0 };
        assert_eq!(parameters.shrink(parameter), expected_value);
    }
    for parameter in MODEL_PARAMETERS {
        for transistor in TRANSISTORS {
            assert_eq!(parameters.model(transistor, parameter), 0.0);
        }
    }
    for parameter in VOLTAGE_PARAMETERS {
        assert_eq!(parameters.voltage(parameter), 0.0);
    }
    for parameter in CAPACITANCE_PARAMETERS {
        for transistor in TRANSISTORS {
            assert_eq!(parameters.capacitance(transistor, parameter), 0.0);
        }
    }
    assert_eq!(parameters.general(GeneralParameter::CapacitanceMethod), 0.0);
    assert_eq!(parameters.general(GeneralParameter::Temperature), 0.0);
    assert_eq!(parameters.general(GeneralParameter::InputSlope), 1000.0);
}

#[test]
fn numeric_parameter_tables_can_be_updated_without_cross_table_aliasing() {
    let mut parameters = TechnologyParameters::default();

    let mut updated_value = 0.25;
    for parameter in SHRINK_PARAMETERS {
        parameters.set_shrink(parameter, updated_value);
        assert_eq!(parameters.shrink(parameter), updated_value);
        updated_value += 1.0;
    }
    for transistor in TRANSISTORS {
        for parameter in MODEL_PARAMETERS {
            parameters.set_model(transistor, parameter, updated_value);
            assert_eq!(parameters.model(transistor, parameter), updated_value);
            updated_value += 1.0;
        }
        for parameter in CAPACITANCE_PARAMETERS {
            parameters.set_capacitance(transistor, parameter, updated_value);
            assert_eq!(parameters.capacitance(transistor, parameter), updated_value);
            updated_value += 1.0;
        }
    }
    for parameter in VOLTAGE_PARAMETERS {
        parameters.set_voltage(parameter, updated_value);
        assert_eq!(parameters.voltage(parameter), updated_value);
        updated_value += 1.0;
    }
    for parameter in GENERAL_PARAMETERS {
        parameters.set_general(parameter, updated_value);
        assert_eq!(parameters.general(parameter), updated_value);
        updated_value += 1.0;
    }

    assert_eq!(
        parameters.model(TransistorType::Nmos, ModelParameter::ThresholdVoltage),
        10.25
    );
    assert_eq!(
        parameters.capacitance(TransistorType::Nmos, CapacitanceParameter::GateArea),
        14.25
    );
}

#[test]
fn simulator_model_and_diagnostic_language_codes_match_alliance() {
    assert_eq!(DEFAULT_MODEL, SimulatorModel::Mos);
    assert_eq!(SimulatorModel::Mos.index(), 0);
    assert_eq!(SimulatorModel::Mos.as_str(), "MOS");
    assert_eq!(SimulatorModel::Mes.index(), 1);
    assert_eq!(SimulatorModel::Mes.as_str(), "MES");

    assert_eq!(DEFAULT_LANGUAGE, Language::English);
    assert_eq!(Language::English.code(), 'E');
    assert_eq!(Language::French.code(), 'F');
}
