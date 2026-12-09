use crate::decision;
use crate::magi_system::balthasar::Balthasar;
use crate::magi_system::casper::Casper;
use crate::magi_system::magi::Magi;
use crate::magi_system::melchior::Melchior;

use crate::magi_system::results_personalities::*;

pub struct Controller {
    mel: Melchior,
    cas: Casper,
    bal: Balthasar,
}

impl Controller {
    pub fn new() -> Self {
        Self {
            mel: Melchior::new(),
            cas: Casper::new(),
            bal: Balthasar::new(),
        }
    }

    pub fn evaluate(&mut self) {
        let (mel_res, cas_res, bal_res) = std::thread::scope(|s| {
            let mel = s.spawn(|| {
                self.mel.make_decision();
                self.mel.evaluate().clone()
            });

            let cas = s.spawn(|| {
                self.cas.make_decision();
                self.cas.evaluate().clone()
            });

            let bal = s.spawn(|| {
                self.bal.make_decision();
                self.bal.evaluate().clone()
            });

            (mel.join().unwrap(), cas.join().unwrap(), bal.join().unwrap())
        });

        let mut total_res = EvaluatedResults::new();

        for item in mel_res
            .results
            .iter()
            .chain(cas_res.results.iter())
            .chain(bal_res.results.iter())
        {
            let current = total_res.get(item.action_type).unwrap();
            total_res.set(item.action_type, current + item.value);
        }

        return ();
    }
}
