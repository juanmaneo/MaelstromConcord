use maelstrom_concord::concord::mbk::logical::{LogicalDatabase, LogicalDirection};

#[test]
fn figure_reports_its_own_handle() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    assert_eq!(
        database
            .get_figure(figure)
            .expect("the figure should exist")
            .get_id(),
        figure,
        "the figure should know the handle it was created with"
    );
}

#[test]
fn database_reports_the_alliance_separator() {
    assert_eq!(
        LogicalDatabase::new().get_separator(),
        '.',
        "SEPAR defaults to a dot"
    );
}

#[test]
fn instance_keeps_model_name_and_terminal_direction() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the figure should be created");
    let model = database
        .create_figure("Model")
        .expect("the model should be created");
    database
        .create_connector(model, "a", None, LogicalDirection::Output)
        .expect("the model connector should be created");
    let signal = database
        .create_signal(
            top,
            1,
            &["s1"],
            maelstrom_concord::concord::mbk::logical::LogicalSignalType::Internal,
        )
        .expect("the signal should be created");
    let id = database
        .create_instance(top, model, "i1", &[signal])
        .expect("the instance should be created");
    let instance = database
        .get_instance(id)
        .expect("the instance should be readable");
    let direction = instance
        .get_terminals()
        .first()
        .map(|terminal| terminal.get_direction());
    assert_eq!(
        (instance.get_model_name(), direction),
        ("model", Some(LogicalDirection::Output)),
        "the instance should report its canonical model name and the model connector direction"
    );
}
