use std::num::NonZeroI64;

use maelstrom_concord::concord::elp::{
    CapacitanceParameter, ChannelPolarity, GridShorts, SimulatorModel, TechnologyParameters,
    TransistorType,
};

const UNSHORTED: GridShorts = GridShorts {
    drain: false,
    source: false,
};

fn scale() -> NonZeroI64 {
    NonZeroI64::new(10).expect("10 is non-zero")
}

#[test]
fn mos_grid_uses_area_and_twice_width_perimeter() {
    let mut parameters = TechnologyParameters::default();
    parameters.set_capacitance(TransistorType::Nmos, CapacitanceParameter::GateArea, 3.0);
    parameters.set_capacitance(
        TransistorType::Nmos,
        CapacitanceParameter::GatePerimeter,
        5.0,
    );
    parameters.set_capacitance(TransistorType::Pmos, CapacitanceParameter::GateArea, 7.0);

    assert_eq!(
        parameters.grid_capacitance(
            SimulatorModel::Mos,
            ChannelPolarity::N,
            20,
            30,
            scale(),
            UNSHORTED
        ),
        38.0,
        "NMOS gate capacitance is W*L/scale^2*CGS + 2*W/scale*CGP"
    );
    assert_eq!(
        parameters.grid_capacitance(
            SimulatorModel::Mos,
            ChannelPolarity::P,
            20,
            30,
            scale(),
            GridShorts {
                drain: true,
                source: true
            }
        ),
        42.0,
        "MOS gate capacitance must ignore the drain/source short flags"
    );
}

#[test]
fn mes_grid_includes_only_unshorted_terminals() {
    let mut parameters = TechnologyParameters::default();
    parameters.set_capacitance(TransistorType::Emes, CapacitanceParameter::GateDrain, 2.0);
    parameters.set_capacitance(TransistorType::Emes, CapacitanceParameter::GateSource, 3.0);
    parameters.set_capacitance(TransistorType::Dmes, CapacitanceParameter::GateDrain, 7.0);
    parameters.set_capacitance(TransistorType::Dmes, CapacitanceParameter::GateSource, 11.0);

    for (drain, source, expected) in [
        (false, false, 30.0),
        (true, false, 18.0),
        (false, true, 12.0),
        (true, true, 0.0),
    ] {
        assert_eq!(
            parameters.grid_capacitance(
                SimulatorModel::Mes,
                ChannelPolarity::N,
                20,
                30,
                scale(),
                GridShorts { drain, source }
            ),
            expected,
            "EMES gate capacitance with drain short {drain} and source short {source}"
        );
    }
    assert_eq!(
        parameters.grid_capacitance(
            SimulatorModel::Mes,
            ChannelPolarity::P,
            20,
            30,
            scale(),
            UNSHORTED
        ),
        108.0,
        "a P-type MES device uses the DMES capacitance row"
    );
}

#[test]
fn global_model_selects_the_row_family_for_either_polarity() {
    let mut parameters = TechnologyParameters::default();
    parameters.set_capacitance(TransistorType::Nmos, CapacitanceParameter::GateArea, 2.0);
    parameters.set_capacitance(TransistorType::Pmos, CapacitanceParameter::GateArea, 3.0);
    parameters.set_capacitance(TransistorType::Emes, CapacitanceParameter::GateDrain, 5.0);
    parameters.set_capacitance(TransistorType::Dmes, CapacitanceParameter::GateDrain, 7.0);

    for (model, polarity, expected) in [
        (SimulatorModel::Mos, ChannelPolarity::N, 12.0),
        (SimulatorModel::Mos, ChannelPolarity::P, 18.0),
        (SimulatorModel::Mes, ChannelPolarity::N, 30.0),
        (SimulatorModel::Mes, ChannelPolarity::P, 42.0),
    ] {
        assert_eq!(
            parameters.grid_capacitance(model, polarity, 20, 30, scale(), UNSHORTED),
            expected,
            "model {model:?} with polarity {polarity:?} must pick its own table row"
        );
    }
}

#[test]
fn grid_capacitance_is_rounded_to_single_precision() {
    let mut parameters = TechnologyParameters::default();
    parameters.set_capacitance(TransistorType::Nmos, CapacitanceParameter::GateArea, 0.1);

    let expected = (0.1_f64 * 6.0) as f32;
    assert_eq!(
        parameters.grid_capacitance(
            SimulatorModel::Mos,
            ChannelPolarity::N,
            20,
            30,
            scale(),
            UNSHORTED
        ),
        expected,
        "the C function returns the double sum cast to float"
    );
}
