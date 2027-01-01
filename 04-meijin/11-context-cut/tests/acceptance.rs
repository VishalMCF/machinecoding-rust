use context_cut::*;

#[test]
fn dependency() {
    let t = [
        Turn {
            costs: &[5],
            open: true,
        },
        Turn {
            costs: &[2, 2],
            open: false,
        },
        Turn {
            costs: &[3],
            open: false,
        },
    ];
    assert_eq!(plan(&t, 10, 1, 1, 1), Plan::Cut(2));
}

#[test]
fn exact() {
    let t = [Turn {
        costs: &[5],
        open: false,
    }];
    assert_eq!(plan(&t, 8, 1, 2, 8), Plan::Keep);
    assert_eq!(plan(&t, 7, 1, 2, 0), Plan::Blocked);
}

#[test]
fn wide() {
    let t = [
        Turn {
            costs: &[u64::MAX, 1],
            open: false,
        },
        Turn {
            costs: &[1],
            open: false,
        },
    ];
    assert_eq!(plan(&t, 3, 0, 0, 2), Plan::Cut(1));
}

#[test]
fn minimal() {
    let t = [
        Turn {
            costs: &[4],
            open: false,
        },
        Turn {
            costs: &[2],
            open: false,
        },
        Turn {
            costs: &[1],
            open: false,
        },
    ];
    assert_eq!(plan(&t, 5, 0, 0, 2), Plan::Cut(1));
}
