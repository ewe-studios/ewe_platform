//! Deterministic simulation tests: the flow, 32 fixed seeds and an injected
//! storage failure.
//!
//! Every test prints its seed on failure, so the same run can be replayed.

use std::collections::BTreeMap;
use std::time::Duration;

use foundation_ai::types::{
    CostStatus, DecisionAnswer, DecisionResponse, UsageCosting, UsageReport,
};
use foundation_ai_agentrpc::proto::v1 as pb;
use foundation_ai_agentrpc_dst::{text_of, TestWorld, SCRIPTED_DECISION_MODEL};
use foundation_core::valtron::sim::SimRuntime;
use foundation_db::testing::FaultStep;

/// The start of the simulated clock.
const START: Duration = Duration::from_secs(1_700_000_000);

/// One run's observable trace. It holds the seeded client identity and the
/// words the scripted model said through the real session turn.
fn trace(seed: u64) -> String {
    SimRuntime::run(seed, START, |sim| {
        let world = TestWorld::in_memory(&sim);
        let enrolled = world.enroll("laptop").expect("the client enrolls");
        let client = world.client_with(&enrolled.access_secret);

        let health = client.health().expect("health").status;
        let info = client.create("alpha").expect("create");
        let events = client.chat_stream("alpha", "hello").expect("the turn runs");
        let text = text_of(&events);
        client.destroy("alpha").expect("destroy");
        let list = client.list().expect("list the instances");

        format!(
            "client_id={} access={} health={} instance={} text={:?} events={} left={}",
            enrolled.client_id,
            enrolled.access_secret,
            health,
            info.name,
            text,
            events.len(),
            list.instances.len()
        )
    })
}

#[test]
fn dst_create_enroll_one_turn_destroy_from_one_seed() {
    SimRuntime::run(42, START, |sim| {
        let world = TestWorld::in_memory(&sim);

        // Enroll: an enrollment secret and a client key become an access secret.
        let enrolled = world.enroll("laptop").expect("the client enrolls");
        assert!(!enrolled.client_id.is_empty(), "seed 42");
        assert!(!enrolled.access_secret.is_empty(), "seed 42");

        let client = world.client_with(&enrolled.access_secret);
        assert_eq!(
            client.health().expect("health").status,
            "serving",
            "seed 42"
        );

        let info = client.create("alpha").expect("create");
        assert_eq!(info.name, "alpha", "seed 42");

        let events = client.chat_stream("alpha", "hello").expect("the turn runs");
        assert_eq!(text_of(&events), "Hi there", "seed 42");
        assert!(
            events.iter().any(|event| matches!(
                event.event,
                Some(foundation_ai_agentrpc::proto::v1::__buffa::oneof::turn_event::Event::Done(_))
            )),
            "the turn ends with Done (seed 42)"
        );

        client.destroy("alpha").expect("destroy");
        assert!(
            client.list().expect("list").instances.is_empty(),
            "no instance remains (seed 42)"
        );
    });
}

#[test]
fn dst_same_seed_gives_identical_traces_for_32_seeds() {
    for seed in 1..=32_u64 {
        let first = trace(seed);
        let second = trace(seed);
        assert_eq!(first, second, "seed {seed}");
        assert!(first.contains("text=\"Hi there\""), "seed {seed}: {first}");
    }
}

#[test]
fn dst_can_enroll_many_clients_from_one_seed() {
    SimRuntime::run(7, START, |sim| {
        let world = TestWorld::in_memory(&sim);
        let laptop = world.enroll("laptop").expect("laptop enrolls");
        let phone = world.enroll("phone").expect("phone enrolls");
        assert_ne!(
            laptop.client_id, phone.client_id,
            "each enrollment gets its own seeded id"
        );
        assert!(
            world.client_with(&phone.access_secret).health().is_ok(),
            "the second client also calls"
        );
    });
}

#[test]
fn dst_injected_storage_failure_gives_a_typed_error() {
    SimRuntime::run(3, START, |sim| {
        let world = TestWorld::with_faulty_storage(&sim, FaultStep::Append);
        let client = world.client();
        let error = client
            .create("alpha")
            .expect_err("the injected store failure ends the create");
        assert_eq!(
            error.current_context().code(),
            foundation_connectrpc::Code::Internal,
            "seed 3: {error:?}"
        );
        assert!(
            error
                .current_context()
                .to_string()
                .contains("injected storage failure at append call 1"),
            "seed 3: {error:?}"
        );
        assert!(
            client.list().expect("list").instances.is_empty(),
            "no instance remains (seed 3)"
        );
    });
}

fn sample_decide_request(model: &str) -> pb::DecideRequest {
    let mut questions = Vec::new();
    questions.push((
        "escalate".to_string(),
        pb::DecisionQuestion {
            kind: Some(pb::__buffa::oneof::decision_question::Kind::Noul(Box::new(
                pb::NoulQuestion {
                    instructions: "Should this ticket escalate to billing?".to_string(),
                    true_criterion: Some("Customer reports double charge".to_string()),
                    false_criterion: Some("General product inquiry".to_string()),
                    ..Default::default()
                },
            ))),
            ..Default::default()
        },
    ));
    let choice_criteria = [
        ("billing".to_string(), "Billing department".to_string()),
        ("support".to_string(), "General support".to_string()),
    ]
    .into_iter()
    .collect();
    questions.push((
        "queue".to_string(),
        pb::DecisionQuestion {
            kind: Some(pb::__buffa::oneof::decision_question::Kind::Choice(
                Box::new(pb::ChoiceQuestion {
                    instructions: "Select the target queue".to_string(),
                    criteria: choice_criteria,
                    ..Default::default()
                }),
            )),
            ..Default::default()
        },
    ));
    questions.push((
        "urgency".to_string(),
        pb::DecisionQuestion {
            kind: Some(pb::__buffa::oneof::decision_question::Kind::Score(
                Box::new(pb::ScoreQuestion {
                    instructions: "Rate urgency".to_string(),
                    criteria: vec!["Low".to_string(), "Medium".to_string(), "High".to_string()],
                    ..Default::default()
                }),
            )),
            ..Default::default()
        },
    ));

    pb::DecideRequest {
        model: model.to_string(),
        state: Some(pb::DecisionState {
            kind: Some(pb::__buffa::oneof::decision_state::Kind::Text(
                "Customer was charged twice for invoice #42.".to_string(),
            )),
            ..Default::default()
        })
        .into(),
        questions: questions.into_iter().collect(),
        ..Default::default()
    }
}

fn sample_decision_response() -> DecisionResponse {
    let mut answers = BTreeMap::new();
    answers.insert(
        "escalate".to_string(),
        DecisionAnswer::Noul { probability: 0.92 },
    );
    let mut choice_probs = BTreeMap::new();
    choice_probs.insert("billing".to_string(), 0.95);
    choice_probs.insert("support".to_string(), 0.05);
    answers.insert(
        "queue".to_string(),
        DecisionAnswer::Choice {
            choice: "billing".to_string(),
            confidence: 0.95,
            probabilities: choice_probs,
        },
    );
    let mut legend = BTreeMap::new();
    legend.insert("0".to_string(), "Low".to_string());
    legend.insert("1".to_string(), "Medium".to_string());
    legend.insert("2".to_string(), "High".to_string());
    let mut score_probs = BTreeMap::new();
    score_probs.insert("0".to_string(), 0.05);
    score_probs.insert("1".to_string(), 0.20);
    score_probs.insert("2".to_string(), 0.75);
    answers.insert(
        "urgency".to_string(),
        DecisionAnswer::Score {
            score: 1.70,
            confidence: 0.75,
            legend,
            probabilities: score_probs,
        },
    );

    DecisionResponse {
        model: SCRIPTED_DECISION_MODEL.to_string(),
        answers,
        usage: UsageReport {
            input: 42.0,
            output: 12.0,
            cache_read: 0.0,
            cache_write: 0.0,
            total_tokens: 54.0,
            cost: UsageCosting::zero(CostStatus::Unknown),
        },
    }
}

#[test]
fn dst_decide_returns_verified_noul_choice_and_score_answers() {
    SimRuntime::run(101, START, |sim| {
        let world = TestWorld::in_memory(&sim);
        world
            .decision_catalog()
            .push_response(Ok(sample_decision_response()));

        let client = world.client();
        let caps = client.get_capabilities().expect("get_capabilities");
        assert!(
            caps.models.iter().any(|m| {
                m.name == SCRIPTED_DECISION_MODEL && m.kind == pb::ModelKind::MODEL_KIND_DECISION
            }),
            "capabilities must list scripted decision model (seed 101)"
        );

        let reply = client
            .decide(sample_decide_request(SCRIPTED_DECISION_MODEL))
            .expect("decide succeeds (seed 101)");
        assert_eq!(reply.model, SCRIPTED_DECISION_MODEL);
        assert_eq!(reply.answers.len(), 3);

        match reply.answers.get("escalate").and_then(|a| a.kind.as_ref()) {
            Some(pb::__buffa::oneof::decision_answer::Kind::Noul(n)) => {
                assert!((n.probability - 0.92).abs() < 1e-6);
            }
            other => panic!("expected noul answer, got {other:?}"),
        }
        match reply.answers.get("queue").and_then(|a| a.kind.as_ref()) {
            Some(pb::__buffa::oneof::decision_answer::Kind::Choice(c)) => {
                assert_eq!(c.choice, "billing");
                assert!((c.confidence - 0.95).abs() < 1e-6);
            }
            other => panic!("expected choice answer, got {other:?}"),
        }
        match reply.answers.get("urgency").and_then(|a| a.kind.as_ref()) {
            Some(pb::__buffa::oneof::decision_answer::Kind::Score(s)) => {
                assert!((s.score - 1.70).abs() < 1e-6);
                assert_eq!(s.legend.len(), 3);
            }
            other => panic!("expected score answer, got {other:?}"),
        }
        let usage = reply.usage.as_option().expect("usage present");
        assert_eq!(usage.input_tokens, 42);
        assert_eq!(usage.output_tokens, 12);
        assert_eq!(usage.total_tokens, 54);
    });
}

#[test]
fn dst_decide_rejects_unknown_decision_model() {
    SimRuntime::run(102, START, |sim| {
        let world = TestWorld::in_memory(&sim);
        let client = world.client();
        let err = client
            .decide(sample_decide_request("unknown-decision-model"))
            .expect_err("unknown model must fail (seed 102)");
        assert_eq!(
            err.current_context().code(),
            foundation_connectrpc::Code::NotFound,
            "seed 102: {err:?}"
        );
        assert_eq!(world.decision_catalog().call_count(), 0);
    });
}

#[test]
fn dst_decide_rejects_empty_questions() {
    SimRuntime::run(103, START, |sim| {
        let world = TestWorld::in_memory(&sim);
        let client = world.client();
        let req = pb::DecideRequest {
            model: SCRIPTED_DECISION_MODEL.to_string(),
            state: Some(pb::DecisionState {
                kind: Some(pb::__buffa::oneof::decision_state::Kind::Text(
                    "Some state".to_string(),
                )),
                ..Default::default()
            })
            .into(),
            ..Default::default()
        };
        let err = client
            .decide(req)
            .expect_err("empty questions must fail (seed 103)");
        assert_eq!(
            err.current_context().code(),
            foundation_connectrpc::Code::InvalidArgument,
            "seed 103: {err:?}"
        );
        assert_eq!(world.decision_catalog().call_count(), 0);
    });
}
