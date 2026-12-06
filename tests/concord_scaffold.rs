use maelstrom_concord::concord;

#[test]
fn concord_exposes_every_alliance_installed_header_package() {
    let inventory = [
        ("abe", concord::abe::UPSTREAM_HEADERS),
        ("abl", concord::abl::UPSTREAM_HEADERS),
        ("abt", concord::abt::UPSTREAM_HEADERS),
        ("abv", concord::abv::UPSTREAM_HEADERS),
        ("asimut", concord::asimut::UPSTREAM_HEADERS),
        ("aut", concord::aut::UPSTREAM_HEADERS),
        ("bdd", concord::bdd::UPSTREAM_HEADERS),
        ("beh", concord::beh::UPSTREAM_HEADERS),
        ("bhl", concord::bhl::UPSTREAM_HEADERS),
        ("btr", concord::btr::UPSTREAM_HEADERS),
        ("bvl", concord::bvl::UPSTREAM_HEADERS),
        ("ctl", concord::ctl::UPSTREAM_HEADERS),
        ("ctp", concord::ctp::UPSTREAM_HEADERS),
        ("druc", concord::druc::UPSTREAM_HEADERS),
        ("elp", concord::elp::UPSTREAM_HEADERS),
        ("fks", concord::fks::UPSTREAM_HEADERS),
        ("fsm", concord::fsm::UPSTREAM_HEADERS),
        ("ftl", concord::ftl::UPSTREAM_HEADERS),
        ("fvh", concord::fvh::UPSTREAM_HEADERS),
        ("genlib", concord::genlib::UPSTREAM_HEADERS),
        ("genpat", concord::genpat::UPSTREAM_HEADERS),
        ("log", concord::log::UPSTREAM_HEADERS),
        ("mbk", concord::mbk::UPSTREAM_HEADERS),
        ("pat", concord::pat::UPSTREAM_HEADERS),
        ("rds", concord::rds::UPSTREAM_HEADERS),
        ("rtd", concord::rtd::UPSTREAM_HEADERS),
        ("rtn", concord::rtn::UPSTREAM_HEADERS),
        ("scl", concord::scl::UPSTREAM_HEADERS),
        ("vbh", concord::vbh::UPSTREAM_HEADERS),
        ("vex", concord::vex::UPSTREAM_HEADERS),
        ("vpn", concord::vpn::UPSTREAM_HEADERS),
    ];

    assert_eq!(inventory.len(), 31);
    assert_eq!(
        inventory
            .iter()
            .map(|(_, headers)| headers.len())
            .sum::<usize>(),
        52
    );
    assert_eq!(
        inventory,
        [
            ("abe", &["abe.h"][..]),
            ("abl", &["abl.h"][..]),
            ("abt", &["abt.h"][..]),
            ("abv", &["abv.h"][..]),
            ("asimut", &["sch.h"][..]),
            ("aut", &["aut.h"][..]),
            ("bdd", &["bdd.h"][..]),
            ("beh", &["beh.h", "cst.h"][..]),
            ("bhl", &["bhl.h"][..]),
            ("btr", &["btr.h"][..]),
            ("bvl", &["bvl.h"][..]),
            ("ctl", &["ctl.h"][..]),
            ("ctp", &["ctp.h"][..]),
            ("druc", &["vrd.h"][..]),
            ("elp", &["elp.h"][..]),
            ("fks", &["fks.h"][..]),
            ("fsm", &["fsm.h"][..]),
            ("ftl", &["ftl.h"][..]),
            ("fvh", &["fvh.h"][..]),
            ("genlib", &["mgn.h", "mbkgen.h", "genlib.h", "dgn.h"][..]),
            ("genpat", &["genpat.h"][..]),
            ("log", &["log.h"][..]),
            (
                "mbk",
                &[
                    "mlu.h", "mlo.h", "mpu.h", "mph.h", "mut.h", "rcn.h", "msl.h"
                ][..],
            ),
            ("pat", &["pat.h", "ppt.h", "phl.h"][..]),
            (
                "rds",
                &["rds.h", "rfm.h", "rtl.h", "rwi.h", "rpr.h", "rut.h"][..]
            ),
            ("rtd", &["rtd.h"][..]),
            ("rtn", &["rtn.h"][..]),
            ("scl", &["scl.h"][..]),
            ("vbh", &["vbh.h", "vbl.h", "vvh.h", "vtl.h", "vpd.h"][..]),
            ("vex", &["vex.h"][..]),
            ("vpn", &["vpn.h"][..]),
        ]
    );
}
