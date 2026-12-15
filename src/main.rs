fn main() {
    println!("Hello, world!");

    let mut root = TreeNode::new(5);

    root.add_value(3);

    root.add_value(4);

    root.add_value(2);

    root.add_value(6);

    root.add_value(8);

    root.add_value(7);

    print!("root {} " , root.value);
    root.print_tree();
}


struct TreeNode
{
    value: u32,
    right_height: u8,
    left_height: u8,

    right_node: Option<Box<TreeNode>>,
    left_node: Option<Box<TreeNode>>
}

impl  TreeNode 
{
    fn new(value: u32) -> Self
    {
        Self{
            value,
            right_height: 0,
            left_height: 0,
            right_node : None,    
            left_node: None
        }
    }    

    fn add_value(&mut self, value: u32)
    {

        println!("Adicionar valor ##### {}", value);

        if value > self.value
        {
            println!("Valor Maior que raiz raiz{} valor {}", self.value, value);
            if self.right_node.is_none()
            {
                println!("Nó folha");
                let new_node = TreeNode::new(value);
                self.right_node = Some(Box::new(new_node));
            }
            else
            {

                println!("Buscar nó folha");
                if let Some(tree_node) = &mut self.right_node {
                    tree_node.add_value(value);
                }
      
            }
        }
        else 
        {
            println!("Valor menor que raiz raiz{} valor {}", self.value, value);
            if self.left_node.is_none()
            {
                println!("Nó folha");
                let new_node = TreeNode::new(value);
                self.left_node = Some(Box::new(new_node));
            }
            else
            {

                println!("Buscar nó folha");
                if let Some(tree_node) = &mut self.left_node {
                    tree_node.add_value(value);
                }
      
            }
        }

    }

    /* 
    fn remove_value(&mut self, value: u32) -> TreeNode
    {
        if value == self.value
        {

        }
    }
    */

    fn print_tree(&self)
    {
        
        if self.right_node.is_none()
        {
            println!("");
        }
        else 
        {
            
            if let Some(tree_node) = &self.right_node
            {
                print!("right {} " , tree_node.value);
                tree_node.print_tree();
            }
      
        }

        if self.left_node.is_none()
        {
            println!("");
        }
        else 
        {
            if let Some(tree_node) = &self.left_node
            {
                print!("left {} " , tree_node.value);
                tree_node.print_tree();
            }
        }    
    }
}