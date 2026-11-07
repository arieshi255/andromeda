use std::path::PathBuf;

use andromeda_common::{
  config::{AndromedaConfig, PluginMessageInstallation, PluginMessageRoute},
  plugin_messages::{InstallationKey, ReceiverKey, RouteCapabilities}
};

use super::model::PluginManifest;

/// A loader-side copy of the host configuration.  It deliberately contains no
/// fallback by plugin label: an absent or ambiguous route is unprivileged.
#[derive(Clone, Debug, Default)]
pub(super) struct MessagePolicy {
  routes: Vec<PluginMessageRoute>
}

fn denied() -> RouteCapabilities {
  RouteCapabilities {
    publish: false,
    receive: false,
    selected_receiver: None
  }
}

impl MessagePolicy {
  pub(super) fn from_config(config: &AndromedaConfig) -> Self {
    Self {
      routes: config.plugin_messages().to_vec()
    }
  }

  pub(super) fn for_manifest(
    &self,
    manifest: &PluginManifest,
    manifest_path: PathBuf,
    binary_path: PathBuf
  ) -> RouteCapabilities {
    match self.publisher_capabilities(manifest, manifest_path, binary_path) {
      PublisherDecision::Authorized(capabilities) => capabilities,
      PublisherDecision::None | PublisherDecision::Denied => denied()
    }
  }

  pub(super) fn capabilities_for(
    &self,
    manifest: &PluginManifest,
    manifest_path: PathBuf,
    binary_path: PathBuf
  ) -> RouteCapabilities {
    let receiver = self.receiver_capabilities(manifest, manifest_path.clone(), binary_path.clone());
    match self.publisher_capabilities(manifest, manifest_path, binary_path) {
      PublisherDecision::Authorized(mut publisher) => {
        // Publisher and receiver grants are independent.  A plugin can be
        // the selected receiver of one route while publishing on another.
        publisher.receive = receiver.receive;
        publisher
      }
      PublisherDecision::None => receiver,
      // An ambiguous publisher tuple is fail-closed for the affected
      // installation; it must not turn into a receiver-only self-grant.
      PublisherDecision::Denied => denied()
    }
  }

  fn publisher_capabilities(
    &self,
    manifest: &PluginManifest,
    manifest_path: PathBuf,
    binary_path: PathBuf
  ) -> PublisherDecision {
    let key = InstallationKey {
      manifest_id: manifest.id.clone(),
      manifest_path,
      binary_path
    };

    // A publisher tuple must occur exactly once.  This is intentionally not a
    // first-wins lookup: ambiguity is a deny result.
    let matching = self
      .routes
      .iter()
      .filter(|route| installation_matches(&route.publisher, &key))
      .collect::<Vec<_>>();
    if matching.is_empty() {
      return PublisherDecision::None;
    }
    if matching.len() != 1 {
      return PublisherDecision::Denied;
    }
    let route = matching[0];
    if !route.publish {
      return PublisherDecision::None;
    }
    let Some(receiver) = route.receiver.as_ref() else {
      return PublisherDecision::Denied;
    };
    if !route.receive {
      return PublisherDecision::Denied;
    }
    let receiver_key = InstallationKey {
      manifest_id: receiver.manifest_id.clone(),
      manifest_path: receiver.manifest_path.clone(),
      binary_path: receiver.binary_path.clone()
    };
    // A route is never a self-grant, even when the tuple is otherwise valid.
    if receiver.manifest_id == manifest.id {
      return PublisherDecision::Denied;
    }
    PublisherDecision::Authorized(RouteCapabilities {
      publish: true,
      receive: false,
      selected_receiver: Some(ReceiverKey {
        plugin_id: receiver.manifest_id.clone(),
        installation_key: receiver_key
      })
    })
  }

  pub(super) fn receiver_capabilities(
    &self,
    manifest: &PluginManifest,
    manifest_path: PathBuf,
    binary_path: PathBuf
  ) -> RouteCapabilities {
    let key = InstallationKey {
      manifest_id: manifest.id.clone(),
      manifest_path,
      binary_path
    };
    // A receiver is authorized only by an explicit route entry.  It is not
    // enough for a publisher to name a label or for the receiver to be found
    // in the discovered plugin set.
    let matches = self
      .routes
      .iter()
      .filter(|route| {
        route.receive &&
          route
            .receiver
            .as_ref()
            .is_some_and(|receiver| installation_matches(receiver, &key))
      })
      .count();
    if matches > 0 {
      RouteCapabilities {
        publish: false,
        receive: true,
        selected_receiver: None
      }
    } else {
      denied()
    }
  }
}

enum PublisherDecision {
  None,
  Authorized(RouteCapabilities),
  Denied
}

fn installation_matches(config: &PluginMessageInstallation, key: &InstallationKey) -> bool {
  config.manifest_id == key.manifest_id &&
    config.manifest_path == key.manifest_path &&
    config.binary_path == key.binary_path
}

#[cfg(test)]
mod tests {
  use super::*;

  fn installation(id: &str, manifest: &str, binary: &str) -> PluginMessageInstallation {
    PluginMessageInstallation {
      manifest_id: id.to_string(),
      manifest_path: PathBuf::from(manifest),
      binary_path: PathBuf::from(binary)
    }
  }

  fn manifest(id: &str) -> PluginManifest {
    PluginManifest {
      id: id.to_string(),
      binary: PathBuf::from("plugin.dll"),
      abi_major: andromeda_abi::ABI_MAJOR,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      version: None,
      hot_update: false,
      dependencies: std::collections::BTreeMap::new()
    }
  }

  #[test]
  fn exact_tuple_is_required_for_publisher_and_receiver() {
    let publisher = installation("publisher", "/p.json", "/p.dll");
    let receiver = installation("receiver", "/r.json", "/r.dll");
    let policy = MessagePolicy {
      routes: vec![PluginMessageRoute {
        publisher: publisher.clone(),
        publish: true,
        receiver: Some(receiver.clone()),
        receive: true
      }]
    };
    let publisher_caps = policy.for_manifest(
      &manifest("publisher"),
      PathBuf::from("/p.json"),
      PathBuf::from("/p.dll")
    );
    assert!(publisher_caps.publish);
    assert_eq!(publisher_caps.selected_receiver.as_ref().unwrap().plugin_id, "receiver");

    let receiver_caps =
      policy.receiver_capabilities(&manifest("receiver"), PathBuf::from("/r.json"), PathBuf::from("/r.dll"));
    assert!(receiver_caps.receive);
  }

  #[test]
  fn distinct_publishers_may_target_one_explicit_receiver() {
    let receiver = installation("receiver", "/r.json", "/r.dll");
    let policy = MessagePolicy {
      routes: vec![
        PluginMessageRoute {
          publisher: installation("publisher-a", "/a.json", "/a.dll"),
          publish: true,
          receiver: Some(receiver.clone()),
          receive: true
        },
        PluginMessageRoute {
          publisher: installation("publisher-b", "/b.json", "/b.dll"),
          publish: true,
          receiver: Some(receiver.clone()),
          receive: true
        },
      ]
    };
    assert!(
      policy
        .for_manifest(
          &manifest("publisher-a"),
          PathBuf::from("/a.json"),
          PathBuf::from("/a.dll")
        )
        .publish
    );
    assert!(
      policy
        .for_manifest(
          &manifest("publisher-b"),
          PathBuf::from("/b.json"),
          PathBuf::from("/b.dll")
        )
        .publish
    );
    assert!(
      policy
        .receiver_capabilities(&manifest("receiver"), PathBuf::from("/r.json"), PathBuf::from("/r.dll"))
        .receive
    );
  }

  #[test]
  fn publisher_and_receiver_roles_are_combined() {
    let policy = MessagePolicy {
      routes: vec![
        PluginMessageRoute {
          publisher: installation("publisher", "/p.json", "/p.dll"),
          publish: true,
          receiver: Some(installation("combined", "/c.json", "/c.dll")),
          receive: true
        },
        PluginMessageRoute {
          publisher: installation("combined", "/c.json", "/c.dll"),
          publish: true,
          receiver: Some(installation("other", "/o.json", "/o.dll")),
          receive: true
        },
      ]
    };
    let capabilities =
      policy.capabilities_for(&manifest("combined"), PathBuf::from("/c.json"), PathBuf::from("/c.dll"));
    assert!(capabilities.publish);
    assert!(capabilities.receive);
    assert_eq!(capabilities.selected_receiver.as_ref().unwrap().plugin_id, "other");
  }

  #[test]
  fn claimed_label_with_mismatched_path_or_id_is_denied() {
    let policy = MessagePolicy {
      routes: vec![PluginMessageRoute {
        publisher: installation("publisher", "/p.json", "/p.dll"),
        publish: true,
        receiver: Some(installation("receiver", "/r.json", "/r.dll")),
        receive: true
      }]
    };
    assert!(
      !policy
        .for_manifest(
          &manifest("publisher"),
          PathBuf::from("/other.json"),
          PathBuf::from("/p.dll")
        )
        .publish
    );
    assert!(
      !policy
        .receiver_capabilities(&manifest("label"), PathBuf::from("/r.json"), PathBuf::from("/r.dll"))
        .receive
    );
    assert!(
      !policy
        .receiver_capabilities(
          &manifest("receiver"),
          PathBuf::from("/other.json"),
          PathBuf::from("/r.dll")
        )
        .receive
    );
  }

  #[test]
  fn missing_grant_and_self_grant_are_denied() {
    let empty = MessagePolicy::default();
    let anonymous = empty.for_manifest(
      &manifest("anonymous"),
      PathBuf::from("/a.json"),
      PathBuf::from("/a.dll")
    );
    assert!(!anonymous.publish && !anonymous.receive && anonymous.selected_receiver.is_none());
    let self_key = installation("same", "/same.json", "/same.dll");
    let policy = MessagePolicy {
      routes: vec![PluginMessageRoute {
        publisher: self_key.clone(),
        publish: true,
        receiver: Some(self_key),
        receive: true
      }]
    };
    let self_grant = policy.for_manifest(
      &manifest("same"),
      PathBuf::from("/same.json"),
      PathBuf::from("/same.dll")
    );
    assert!(!self_grant.publish && !self_grant.receive && self_grant.selected_receiver.is_none());
  }

  #[test]
  fn duplicate_publisher_tuple_is_denied_without_first_wins() {
    let publisher = installation("publisher", "/p.json", "/p.dll");
    let policy = MessagePolicy {
      routes: vec![
        PluginMessageRoute {
          publisher: publisher.clone(),
          publish: true,
          receiver: Some(installation("receiver-a", "/a.json", "/a.dll")),
          receive: true
        },
        PluginMessageRoute {
          publisher,
          publish: true,
          receiver: Some(installation("receiver-b", "/b.json", "/b.dll")),
          receive: true
        },
      ]
    };
    let capabilities = policy.capabilities_for(
      &manifest("publisher"),
      PathBuf::from("/p.json"),
      PathBuf::from("/p.dll")
    );
    assert!(!capabilities.publish && !capabilities.receive && capabilities.selected_receiver.is_none());
  }
}
