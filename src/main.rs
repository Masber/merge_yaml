use serde::de::Error;
use serde_yaml::{Mapping, Value};
use std::collections::BTreeMap;

fn merge_yaml(a: &mut Value, b: &Value) {
    match (a, b) {
        // If both values are mappings, iterate through the second mapping
        // and insert its values into the first, effectively overwriting
        // any existing keys with the new values.
        (Value::Mapping(a_map), Value::Mapping(b_map)) => {
            for (k, v) in b_map {
                a_map.insert(k.clone(), v.clone());
            }
        }
        // Add other specific cases here if you need to handle sequences or scalars differently.
        // For example, merging arrays or handling specific overwrite logic for scalars.
        _ => {
            // If the values do not match the expected types for merging,
            // or if you simply want to overwrite `a` with `b` in cases not
            // handled above, you can uncomment the line below.
            // *a = b.clone();
        }
    }
}

fn combine_yaml_values(value1: &Value, value2: &Value) -> Value {
    match (value1, value2) {
        // If both values are maps, combine them
        (Value::Mapping(map1), Value::Mapping(map2)) => {
            let combined_map: BTreeMap<_, _> = map1
                .iter()
                .chain(map2.iter())
                .map(|(k, v)| (k.clone(), combine_yaml_values(v, &map2.get(k).unwrap_or(&Value::Null))))
                .collect();

            Value::Mapping(combined_map)
        }

        // If both values are sequences, concatenate them
        (Value::Sequence(seq1), Value::Sequence(seq2)) => {
            let combined_seq: Vec<_> = seq1
                .iter()
                .chain(seq2.iter())
                .map(|v| combine_yaml_values(v, &Value::Null))
                .collect();

            Value::Sequence(combined_seq)
        }

        // For all other cases, keep the second value
        (_, v) => v.clone(),
    }
}

fn dot_notation_to_yaml(dot_notation: &str) -> Result<serde_yaml::Value, serde_yaml::Error> {
    let parts: Vec<&str> = dot_notation.split('=').collect();
    if parts.len() != 2 {
        return Err(serde_yaml::Error::custom("Invalid format"));
    }

    let keys: Vec<&str> = parts[0].trim().split('.').collect();
    let value_str = parts[1].trim().trim_matches('"'); // Remove leading and trailing quotes
    let value: Value = Value::String(value_str.to_string());

    let mut root = Value::Mapping(Mapping::new());
    let mut current_level = &mut root;

    for (i, &key) in keys.iter().enumerate() {
        if i == keys.len() - 1 {
            // Last key, assign the value
            if let Value::Mapping(map) = current_level {
                map.insert(Value::String(key.to_string()), value.clone());
            }
        } else {
            // Not the last key, create or use existing map
            let next_level = if let Value::Mapping(map) = current_level {
                if map.contains_key(&Value::String(key.to_string())) {
                    // Use existing map
                    map.get_mut(&Value::String(key.to_string())).unwrap()
                } else {
                    // Create new map and insert
                    map.insert(
                        Value::String(key.to_string()),
                        Value::Mapping(Mapping::new()),
                    );
                    map.get_mut(&Value::String(key.to_string())).unwrap()
                }
            } else {
                // In case the structure is not as expected; should not happen in this logic
                return Err(serde_yaml::Error::custom(
                    "Unexpected structure encountered",
                ));
            };
            current_level = next_level;
        }
    }

    Ok(root)
}

fn main() {
    let mut yaml1 = serde_yaml::from_str::<Value>(
        "
        key1:
          key1_1: value1_1
          key_1_2: value1_2
        key2: value2
        ",
    )
    .unwrap();
    let yaml2 = serde_yaml::from_str::<Value>(
        "
        key1:
          key1_1: new_value1_1
        key2: new_value2
        key3: value3
        ",
    )
    .unwrap();

    println!("YAML1:\n{}", serde_yaml::to_string(&yaml1).unwrap());
    println!("YAML2:\n{}", serde_yaml::to_string(&yaml2).unwrap());

    merge_yaml(&mut yaml1, &yaml2);

    println!("MERGED YAML:\n{}", serde_yaml::to_string(&yaml1).unwrap());

    let dot_notation = "key_a.key_b = \"1\"";

    let yaml = dot_notation_to_yaml(dot_notation).unwrap();

    let dot_notation_2 = "key3.key3_1.key3_2 = \"new_value3_2\"";

    let yaml_2 = dot_notation_to_yaml(dot_notation_2).unwrap();

    println!("{}", serde_yaml::to_string(&yaml_2).unwrap());

    merge_yaml(&mut yaml1, &yaml);
    merge_yaml(&mut yaml1, &yaml_2);

    println!("{}", serde_yaml::to_string(&yaml1).unwrap());
}
