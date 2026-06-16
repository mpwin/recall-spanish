use std::collections::HashMap;
use std::fs;
use std::path::Path;

use saphyr::{LoadableYamlNode, Yaml};

use crate::vocab::{
    Ending,
    Gender,
    Noun,
    Regularity,
    Tense,
    Verb,
    Vocab,
    Word,
};

pub fn load_vocab_from_yaml(path: &Path) -> Vec<Vocab> {
    let source = fs::read_to_string(path).unwrap();
    let yaml_docs = Yaml::load_from_str(&source).unwrap();
    let doc = &yaml_docs[0];
    let mut vocab = Vec::new();

    for section in doc.as_vec().unwrap() {
        for (key, entries) in section.as_mapping().unwrap() {
            let category = key.as_str().unwrap();

            match category {
                "Adjectives" => {
                    for entry in entries.as_vec().unwrap() {
                        vocab.push(Vocab::Adjective(word_from_yaml(entry)));
                    }
                }
                "Nouns" => {
                    for gender_group in entries.as_vec().unwrap() {
                        for (gender_key, gender_entries) in gender_group.as_mapping().unwrap() {
                            let gender = match gender_key.as_str().unwrap() {
                                "Masculine" => Gender::Masculine,
                                "Feminine" => Gender::Feminine,
                                _ => continue,
                            };
                            for entry in gender_entries.as_vec().unwrap() {
                                vocab.push(Vocab::Noun(Noun {
                                    word: word_from_yaml(entry),
                                    gender
                                }));
                            }
                        }
                    }
                }
                "Verbs" => {
                    for ending_group in entries.as_vec().unwrap() {
                        for (ending_key, ending_entries) in ending_group.as_mapping().unwrap() {
                            let ending = match ending_key.as_str().unwrap() {
                                "ar" => Ending::Ar,
                                "er" => Ending::Er,
                                "ir" => Ending::Ir,
                                _ => continue,
                            };
                            for entry in ending_entries.as_vec().unwrap() {
                                let regularity = match entry.as_mapping_get("reg").and_then(Yaml::as_str) {
                                    Some("orthographic") => Regularity::Orthographic,
                                    Some("irregular") => Regularity::Irregular,
                                    _ => Regularity::Regular,
                                };
                                let mut conjugations = HashMap::new();
                                if let Some(conj) = entry.as_mapping_get("conj").and_then(Yaml::as_mapping) {
                                    for (tense_key, tense_entries) in conj {
                                        let tense = match tense_key.as_str().unwrap() {
                                            "future" => Tense::Future,
                                            "imperfect" => Tense::Imperfect,
                                            "present" => Tense::Present,
                                            "preterite" => Tense::Preterite,
                                            _ => continue,
                                        };
                                        let forms: Vec<String> = tense_entries.as_vec().unwrap()
                                            .iter()
                                            .map(|entry| entry.as_str().unwrap().to_string())
                                            .collect();
                                        conjugations.insert(tense, forms.try_into().unwrap());
                                    }
                                }
                                vocab.push(Vocab::Verb(Verb {
                                    word: word_from_yaml(entry),
                                    ending,
                                    regularity,
                                    conjugations,
                                }));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    vocab
}

fn word_from_yaml(entry: &Yaml) -> Word {
    let spanish = entry["es"].as_str().unwrap().to_string();
    let english = entry["en"].as_str().unwrap().to_string();
    Word::new(spanish, english)
}
