fn can_see(&self, viewer: ShipId, target: ShipId) -> bool {\
&#x20;       if let Some(viewer_ship) = self.status_of(viewer) \
&#x20;           && let Some(target_ship) = self.status_of(target) {\
&#x20;           match viewer_ship {\
&#x20;               ShipStatus::Afloat {viewer_position, ..} => {\
&#x20;                   match target_ship {\
&#x20;                       ShipStatus::Afloat {target_position, ..} => {\
&#x20;                           visible(&self.map, viewer_position, target_position, self.params.vision_range)\
&#x20;                       },\
&#x20;                       \_ => {},\
&#x20;                   }\
&#x20;               },\
&#x20;               \_ => {},\
&#x20;           }\
&#x20;       }    \
&#x20;       None\
&#x20;   }
