fn look(input: Vec<&str>) -> Result<&str, &str> {
    if input.len() != 1 {
        return Err("Invalid input");
    }
    println!("OK");
    Ok("You look at the room") //Parser la description de la room dans le json et la renvoyer
    // Ne doit jamais rater sauf mauvais input
}

fn connect(input: Vec<&str>) -> Result<&str, &str> {
    if input.len() != 2 {
        return Err("Invalid input");
    }

    // Checker ici si le pseudo existe déjà, si la connexion réussit, si le joueur qui input la commande n'est pas déjà connecté
    // Le sujet ne demande que de checker si le nom est déjà utilisé mais mieux vaut checker les 2 autres edge cases quand même
    // Nom déjà utilisé -> return Err("ERR 201 NAME_IN_USE"). voir partie 8.2 du document RFC pour clarifier si on doit renvoyer le code d'erreur ou sa description
    // Empêcher toutes les commandes tant que connect n'a pas été fait

    println!("{} is connected", input[1]); //Envoyer ça à tous les joueurs plutôt que juste le print
    Ok("Ok connected")
}

fn quit(input: Vec<&str>) -> Result<&str, &str> {
    // Ne doit jamais crash
    if input.len() != 1{
        return Err("Invalid input");
    }
    Ok("OK bye")
}

fn move_player(input: Vec<&str>) -> Result<&str, &str> {
    fn check_direction(direction: &str) -> Result<&str, &str> {
        if direction.to_uppercase().as_str() != "NORTH"{ //Remplacer par le parsing du json
            return Ok("Ok room=2");
        }
        Err("ERR 301 NO_EXIT")
    }
    if input.len() != 2 {
        return Err("Invalid input");
    }
    return match input[1].to_uppercase().as_str() {
        "NORTH" | "SOUTH" | "EAST" | "WEST" => check_direction(input[1]), //Checker si room accessible et renvoyer son nom
        &_ => Err("Invalid input")
    };
}

pub fn cli(user_input: &str) -> Result<&str, &str> {
    if user_input != ""{
        let user_input = user_input.split(" ");
        let mut parsed_input: Vec<&str> = Vec::new();
        for input in user_input{
            parsed_input.push(input.trim());
        }
        if parsed_input.len() > 2{
            return Err("Invalid input");
        }
        return match parsed_input[0].to_uppercase().as_str() {
            "CONNECT" => connect(parsed_input), //serveur
            "LOOK" => look(parsed_input),
            "MOVE" => move_player(parsed_input),
            "QUIT" => quit(parsed_input), //serveur
//            "CHAT" => chat(parsed_input), //serveur
//            "WHO" => who(parsed_input), //serveur
//            "GROUP" => group(parsed_input), //serveur
//            "TAKE" => take(parsed_input),
//            "DROP" => drop(parsed_input),
//            "INVENTORY" => inventory(parsed_input),
//            "TALK" => talk(parsed_input),
//            "ATTACK" => attack(parsed_input),
//            "STATUS" => status(parsed_input),
//            "QUEST" => quest(parsed_input),
//            "QUESTS" => quests(parsed_input),        
            &_ => Err("Invalid input")
        };
    }
    Ok("")
}

// Certaines commandes doivent renvoyer un message pour le serveur et un élément pour le/les joueur(s) ?
