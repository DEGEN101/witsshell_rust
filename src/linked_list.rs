struct Node {
    value: String,
    next: Option<Box<Node>>,
}

pub struct SinglyLinkedList {
    head: Option<Box<Node>>,
    size: u32,
}

impl SinglyLinkedList {
    pub fn new() -> SinglyLinkedList {
        SinglyLinkedList {
            head: Option::None,
            size: 0,
        }
    }

    pub fn push_back(&mut self, value: String) {
        if self.head.is_none() {
            self.head = Some(Box::new(Node {
                value,
                next: Option::None,
            }));
            self.size += 1;
            return;
        }

        let mut current = &mut self.head;

        while let Some(node) = current {
            current = &mut node.next;
        }

        *current = Some(Box::new(Node {
            value,
            next: Option::None,
        }));
        self.size += 1;
    }

    pub fn pop_front(&mut self) -> Option<String> {
        let old_head = self.head.take()?;
        self.head = old_head.next;
        self.size -= 1;
        Some(old_head.value)
    }

    pub fn size(&self) -> u32 {
        self.size
    }

    pub fn to_vec(&mut self) -> Vec<String> {
        let mut result: Vec<String> = Vec::new();

        let mut current = &mut self.head;
        while let Some(node) = current {
            result.push(node.value.clone());
            current = &mut node.next;
        }
        result
    }

    pub fn clear(&mut self) {
        while self.size != 0 {
            self.pop_front();
        }
    }

    pub fn print(&self) {
        let mut current = &self.head;
        while let Some(node) = current {
            print!("[{}] -> ", node.value);
            current = &node.next;
        }
        println!("[nil]");
    }

    pub fn clone(&self) -> SinglyLinkedList {
        let mut copy = SinglyLinkedList::new();
        let mut current = &self.head;
        while let Some(node) = current {
            copy.push_back(node.value.clone());
            current = &node.next;
        }
        copy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let mut sll = SinglyLinkedList::new();

        sll.push_back(String::from("0"));

        assert_eq!(String::from("0"), sll.head.as_ref().unwrap().value);
    }
}
