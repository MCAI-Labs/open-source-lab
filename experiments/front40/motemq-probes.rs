// SPDX-License-Identifier: MIT
// Append to crates/mqtt-router/src/routes.rs in the isolated source tree.
#[cfg(test)]
mod mcai_front40 {
    use super::Routes;
    use mqtt_auth::valid_filter;
    use mqtt_protocol::valid_topic_name;

    #[test]
    fn os002_topic_and_filter() {
        let cases = [
            ("sensor/room1/temp", true, true),
            ("sensor/+/temp", false, true),
            ("sensor/#/temp", false, false),
            ("sensor/#", false, true),
        ];
        for (input, publish, subscribe) in cases {
            let observed = (valid_topic_name(input), valid_filter(input));
            println!("{input}: publish={}, subscribe={}", observed.0, observed.1);
            assert_eq!(observed, (publish, subscribe), "{input}");
        }
    }

    fn ordinary_candidates<'a>(routes: &'a Routes, topic: &str) -> Vec<&'a str> {
        let mut candidates: Vec<_> = routes.candidates(topic).ordinary().collect();
        candidates.sort_unstable();
        candidates
    }

    #[test]
    fn os003_candidates() {
        let mut routes = Routes::default();
        routes.add("room", "sensor/room1/temp");
        routes.add("any", "sensor/+/temp");
        routes.add("other", "sensor/room2/#");
        let cases: [(&str, &[&str]); 3] = [
            ("sensor/room1/temp", &["any", "room"]),
            ("sensor/room2/temp", &["any", "other"]),
            ("outside/room1/temp", &[]),
        ];
        for (topic, expected) in cases {
            let observed = ordinary_candidates(&routes, topic);
            println!("{topic}: {observed:?}");
            assert_eq!(observed, expected);
        }
    }

    #[test]
    fn os004_overlap_after_remove() {
        let mut routes = Routes::default();
        routes.add("a", "sensor/+/temp");
        routes.add("a", "sensor/room1/temp");
        routes.add("b", "sensor/#");

        let topic = "sensor/room1/temp";
        let before = ordinary_candidates(&routes, topic);
        println!("before remove: {before:?}");
        assert_eq!(before, ["a", "b"]);

        routes.remove("a", "sensor/room1/temp");
        let after_exact = ordinary_candidates(&routes, topic);
        println!("after exact remove: {after_exact:?}");
        assert_eq!(after_exact, ["a", "b"]);

        routes.remove("a", "sensor/+/temp");
        let after_both = ordinary_candidates(&routes, topic);
        println!("after both removed: {after_both:?}");
        assert_eq!(after_both, ["b"]);
    }
}
