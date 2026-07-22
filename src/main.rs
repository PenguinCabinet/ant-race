use std::io::{self, Write};
use std::thread;
use std::time::Duration;
use std::marker::PhantomData;
use std::collections::VecDeque;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{self, ClearType},
};

#[derive(PartialEq)]
enum AntKind{
    NPC,
    Player
}

struct Ant {
    v: f32,
    y: u32,
    x: f32,
    color: String,
    kind: AntKind,   
}

const race_width:u32 = 40;
const NPC_ant_a_forward:f32 = 1e-4;
const NPC_ant_a_backward:f32 = -1e-6;
const Player_ant_a_forward:f32 = 1e-3;
const Player_ant_a_backward:f32 = -1e-5;

impl Ant {
    fn move_forward(&mut self) {
        self.x += self.v;
    }
    fn print(&self) {
        print!("\x1b[{};{}H", self.y+1, ((race_width as i32)-(self.x as i32)).max(0));
        print!("🐜");
        print!("\x1b[{};{}H", self.y+1, ((race_width as i32)-(self.x as i32)).max(0)+3);
        print!("{}",self.color);
    }
}

fn calc_player_a(keys: &VecDeque<KeyCode>) -> f32{
    let mut player_a=0.0;
    if let Some(mut last_key)=keys.front(){
        for key in keys.iter() {
            if last_key!=key{
                player_a+=1.0;
                last_key=key;
            }
        }
    }

    return Player_ant_a_forward*player_a;
}

fn calc_ranking(ants: &Vec<Ant>) ->u32{
    let player_x=ants[0].x;

    let mut count_ahead_than_player = 0;
    for ant in ants{
        if ant.kind==AntKind::NPC{
            if ant.x>player_x{
                count_ahead_than_player+=1;
            }
        }
    }

    return count_ahead_than_player+1;
}


fn game_UI_print(ants_len:usize,ranking:u32,Is_game_end:bool){
    print!("\x1b[{};{}H", 0,0);
    print!("Your Ranking:{}",ranking); 
    if Is_game_end{
        print!(" Finish!!");
    } 

    for i in 0..ants_len{
        print!("\x1b[{};{}H", i+2,race_width-(2 as u32));
        print!("|");
        print!("\x1b[{};{}H", i+2,5);
        print!("|");
    }
}

fn game_main() -> u32{
     terminal::enable_raw_mode().unwrap();

    let mut ants = vec![
        Ant{v:0.0,x:0.0,y:1,color:"🟢".to_string(),kind:AntKind::Player},
        Ant{v:0.0,x:0.0,y:2,color:"🟦".to_string(),kind:AntKind::NPC},
        Ant{v:0.0,x:0.0,y:3,color:"🟨".to_string(),kind:AntKind::NPC},
        Ant{v:0.0,x:0.0,y:4,color:"🟥".to_string(),kind:AntKind::NPC},
        Ant{v:0.0,x:0.0,y:5,color:"🟪".to_string(),kind:AntKind::NPC},
        Ant{v:0.0,x:0.0,y:6,color:"🟫".to_string(),kind:AntKind::NPC},
    ];

    let mut ranking=0;
    let mut player_move_keys = VecDeque::new();
    while(true){

        //キー入力を事前にqueueに記録しておく。プレーヤーの速度決定で使う
        while event::poll(Duration::from_millis(10)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                // 押下イベントだけを処理
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match key.code {
                    KeyCode::Left | KeyCode::Right => {
                        player_move_keys.push_back(key.code);
                    }
                    KeyCode::Enter => {
                        if ants[0].x>=race_width as f32{
                            //Finish時のみエンターで終了
                            return ranking;
                        }
                    }
                    KeyCode::Esc | KeyCode::Char('q') => {
                        //Escでゲーム終了
                        return 0;
                    }
                    _ => {}
                }
            }
        }


        //画面を初期化
        print!("\x1b[H\x1b[2J");
        io::stdout().flush().unwrap();
        
        //プレーヤーがゴールしたら、その時点で順位を凍結
        if !(ants[0].x>=race_width as f32){
            ranking=calc_ranking(&ants);
        }
        game_UI_print(ants.len(),ranking,ants[0].x>=race_width as f32);

        //antたちをプリント
        for ant in &ants {
            ant.print();
        }
        io::stdout().flush().unwrap();

        //NPCのantの速度の確定
        //下の方のアリを少し高速にする
        for (i, ant) in ants.iter_mut().enumerate() {
            if ant.kind==AntKind::NPC{
                ant.v=(ant.v+rand::random_range(NPC_ant_a_backward..(NPC_ant_a_forward*(1.0+0.2*(i as f32))))).max(0.0);
            }
        }

        //Playerのantの速度確定
        if !player_move_keys.is_empty(){
            ants[0].v+=calc_player_a(&player_move_keys);
            ants[0].v=(ants[0].v+Player_ant_a_backward).max(0.0);
        }

        //キューを削除する
        //次のループで前回と反対の矢印キーから始まるか確認するため、最後の矢印キーはキューに入れておく
        //最後のlast_keyと最後のキューの要素は同一になるのでこの実装で問題ないはず(例：右左左左)
        if let Some(&back_elem) = player_move_keys.back() {
            player_move_keys.clear();
            player_move_keys.push_back(back_elem);
        }

        //antたちを速度分だけ移動
        for ant in &mut ants {
            ant.move_forward();
        }

        //プレーヤーantがゴールした場合ゲーム終了
    }

    //順位を戻り値
    return 1;
}

fn main() {
    game_main();
}
