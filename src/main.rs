use std::io;
use std::collections::HashMap;
//wrapper to interact with the llm itself
type EntityID = u64;
type ActionID = u64;
#[derive(Debug, Clone)]
struct Entity{
    id:EntityID,
    name:String,
    attributes: HashMap<String,String>
}
#[derive(Debug, Clone)]
struct Action{
    id:ActionID,
    name:String,
    agent:EntityID,
    target:Option<EntityID>,
    attributes: HashMap<String, String>
}
#[derive(Debug, Clone)]
struct Relationship{
    subject: EntityID,
    object: EntityID,
    relationship: String
}
#[derive(Debug, Clone, PartialEq)]
enum ConceptType{
    Object,
    Attribute,
    Action,
    Relationship
}
struct Vocabulary{
    concepts: HashMap<String, ConceptType>
}
impl Vocabulary{
    fn new()->Self{
        Self { concepts: HashMap::new() }
    }
    fn register(&mut self, name: &str, kind: ConceptType)
    {
        self.concepts.insert(name.to_string(), kind);
    }
    fn exists(&self, name: &str)->bool
    {
        self.concepts.contains_key(name)
    }
    fn list(&self, kind: ConceptType)->Vec<&str>
    {
        let mut names: Vec<&str> = self.concepts
            .iter()
            .filter(|(_, k)| **k == kind)
            .map(|(name, _)| name.as_str())
            .collect();
        names.sort();
        names
    }
}
struct World{
    vocabulary: Vocabulary,
    entities: Vec<Entity>,
    actions: Vec<Action>
}
impl World{
    fn new()->Self{
        Self { vocabulary: Vocabulary::new(), entities: Vec::new(), actions: Vec::new() }
    }
    // Builds an attribute map and records each attribute name
    fn make_attributes(&mut self, pairs: &[(&str, &str)])->HashMap<String,String>
    {
        let mut map = HashMap::new();
        for (key, value) in pairs {
            self.vocabulary.register(key, ConceptType::Attribute);
            map.insert(key.to_string(), value.to_string());
        }
        map
    }
    fn add_entity(&mut self, name: &str, attributes: &[(&str, &str)])->EntityID
    {
        let id = self.entities.len() as EntityID + 1;
        let attributes = self.make_attributes(attributes);
        self.vocabulary.register(name, ConceptType::Object);
        self.entities.push(Entity { id, name: name.to_string(), attributes });
        id
    }
    fn add_action(&mut self, name: &str, agent: EntityID, target: Option<EntityID>,
                  attributes: &[(&str, &str)])->ActionID
    {
        let id = self.actions.len() as ActionID + 1;
        let attributes = self.make_attributes(attributes);
        self.vocabulary.register(name, ConceptType::Action);
        self.actions.push(Action { id, name: name.to_string(), agent, target, attributes });
        id
    }
}
// llm parts
struct Transformer{
    weights: Vec<f64>,
    bias: f64
}
struct Layer{
    neurons: Vec<Transformer>
}
struct Network{
    layers: Vec<Layer>
}
impl Network {
    fn new()->Self
    {
        Self {layers: Vec::new()}
    }
    fn forward(&self, input: &[f64]) -> Vec<f64> {
        let mut current = input.to_vec();

        for layer in &self.layers {
            let mut next = Vec::new();

            for neuron in &layer.neurons {
                let sum: f64 = neuron.weights
                    .iter()
                    .zip(&current)
                    .map(|(w, x)| w * x)
                    .sum();

                let result = (sum + neuron.bias).max(0.0);

                next.push(result);
            }

            current = next;
        }

        return current;
    }
    fn calculate_loss(
        expected: &[f64],
        actual: &[f64]
    ) -> f64 {
        let mut loss = 0.0;

        for (e, a) in expected.iter().zip(actual) {
            loss += (e - a).powi(2);
        }

        return loss / expected.len() as f64;
    }
}
fn main()
{
    let mut world = World::new();

    let john = world.add_entity("john", &[("age", "30")]);
    let ball = world.add_entity("ball", &[("color", "red"), ("size", "small")]);
    world.add_action("kick", john, Some(ball), &[("speed", "fast")]);

    // Lists of unique names
    println!("Objects:    {:?}", world.vocabulary.list(ConceptType::Object));
    println!("Actions:    {:?}", world.vocabulary.list(ConceptType::Action));
    println!("Attributes: {:?}", world.vocabulary.list(ConceptType::Attribute));

    // Lists of the actual items
    for e in &world.entities {
        println!("entity {}: {} {:?}", e.id, e.name, e.attributes);
    }
    for a in &world.actions {
        println!("action {}: {} agent={} target={:?} {:?}",
                 a.id, a.name, a.agent, a.target, a.attributes);
    }
    let mut inp = String::new();
    println!("press ENTER to exit");
    io::stdin().read_line(&mut inp).expect("no");

}