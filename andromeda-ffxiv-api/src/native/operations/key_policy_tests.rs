use super::key_policy::{
  ClosureKeyExtractor, DefaultKeyExtractor, PairKeyExtractor, PairKeySource, StaticKeyExtractor
};

#[derive(Debug, PartialEq)]
struct NonCopyPair {
  key: String,
  value: Vec<u8>
}

impl PairKeySource<String> for NonCopyPair {
  fn first_key(&self) -> &String {
    &self.key
  }
}

fn dispatch<'a, E, Input: ?Sized, Key: ?Sized>(policy: &E, value: &'a Input) -> &'a Key
where
  E: StaticKeyExtractor<Input, Key>
{
  policy.extract_key(value)
}

fn select_key(value: &NonCopyPair) -> &String {
  &value.key
}

#[test]
fn default_key_extractor_preserves_identity_and_lifetime() {
  let value = String::from("owned-key");
  let key = dispatch::<DefaultKeyExtractor, String, String>(&DefaultKeyExtractor, &value);
  assert_eq!(key, &value);
}

#[test]
fn pair_extractor_selects_a_non_copy_owned_key_without_layout_casting() {
  let pair = NonCopyPair {
    key: String::from("first"),
    value: vec![1, 2, 3]
  };
  let key = dispatch::<PairKeyExtractor, NonCopyPair, String>(&PairKeyExtractor, &pair);
  assert_eq!(key, "first");
  assert_eq!(pair.value, vec![1, 2, 3]);
}

#[test]
fn closure_policy_supports_custom_key_selection_with_a_borrowed_lifetime() {
  let pair = NonCopyPair {
    key: String::from("closure-key"),
    value: vec![9]
  };
  let policy = ClosureKeyExtractor(select_key);
  let key = <ClosureKeyExtractor<_> as StaticKeyExtractor<NonCopyPair, String>>::extract_key(&policy, &pair);
  assert_eq!(key, "closure-key");
}

#[test]
fn changing_pair_selection_is_observable() {
  let pair = NonCopyPair {
    key: String::from("first"),
    value: vec![7]
  };
  let key = PairKeyExtractor.extract_key(&pair);
  assert_eq!(key, "first");
  assert_ne!(key, "not-the-first-field");
}
