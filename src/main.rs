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

impl Ant {
    fn move_forward(&mut self) {
        self.x += self.v;
    }
    fn print(&self) {
        print!("\x1b[{};{}H", self.y+1, (10-(self.x as i32)).max(0));
        print!("🐜");
        print!("{}",self.color);
    }
}

fn calc_player_v(keys: &VecDeque<KeyCode>) -> f32{
    let mut player_v=0.0;
    if let Some(mut last_key)=keys.front(){
        for key in keys.iter() {
            if last_key!=key{
                player_v+=1.0;
                last_key=key;
            }
        }
    }

    return 1e-6*player_v;
}

fn game_main() -> i32{
     terminal::enable_raw_mode().unwrap();

    let mut ants = vec![
        Ant{v:0.0,x:0.0,y:1,color:"🟥".to_string(),kind:AntKind::Player},
        Ant{v:0.0,x:0.0,y:2,color:"🟦".to_string(),kind:AntKind::NPC},
    ];

    let mut player_move_keys = VecDeque::new();
    while(true){
        //画面を初期化
        print!("\x1b[H\x1b[2J");

        //キー入力を事前にqueueに記録しておく。プレーヤーの速度決定で使う
        while event::poll(Duration::ZERO).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                // 押下イベントだけを処理
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match key.code {
                    KeyCode::Left | KeyCode::Right => {
                        player_move_keys.push_back(key.code);
                    }
                    KeyCode::Esc | KeyCode::Char('q') => {
                        //Escでゲーム終了
                        return -1;
                    }
                    _ => {}
                }
            }
        }


        //antたちをプリント
        for ant in &ants {
            ant.print();
        }

        //NPCのantの速度の確定
        for ant in &mut ants {
            if ant.kind==AntKind::NPC{
                ant.v=(ant.v+rand::random_range(-1e-7..1e-7)).max(0.0);
            }
        }

        //Playerのantの速度確定
        for ant in &mut ants {
            if !player_move_keys.is_empty() && ant.kind==AntKind::Player{
                //ant.v=(ant.v-1e10).max(0.0);

                ant.v+=calc_player_v(&player_move_keys);
                break;
            }
        }

        //キューを削除する
        //次のループで前回と反対の矢印キーから始まるか確認するため、最後の矢印キーはキューに入れておく
        //最後のlast_keyと最後のキューの要素は同一になるのでこの実装で問題ないはず(例：右左左左)
        if let Some(&temp) = player_move_keys.back() {
            player_move_keys.clear();
            player_move_keys.push_back(temp);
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
