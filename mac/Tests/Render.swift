import AppKit

@main @MainActor enum Render {
    static func main() throws {
        precondition(Season.all.count == 72)
        precondition(Season.all.allSatisfy { $0.title.first?.isUppercase == true })
        let spring = Moment(day: 87, minute: 720)
        precondition(spring.season.title == "First Cherry Blossoms" && spring.date == "Mar 28")
        precondition(spring.time == "12:00 PM" && Moment(day: 1, minute: 0).time == "12:00 AM")
        for d in 1...365 {
            var m = Moment(day: d, minute: 0)
            let a = m.season
            m.step(1)
            precondition(m.season.number == a.number % 72 + 1)
            m.step(-1)
            precondition(m.season == a)
        }
        for landscape in Landscape.allCases {
            let recipe = Recipe(landscape: landscape)
            func pixels(_ recipe: Recipe, _ day: Double, _ sky: Sky = .clear, hour: Double = 12) throws -> Data {
                let art = try Engine.render(recipe, day: day, hour: hour, sky: sky, width: 160)
                return art.dataProvider!.data! as Data
            }
            let first = try pixels(recipe, 1)
            let last = try pixels(recipe, 366)
            precondition(first == last)
            for hour in [12.0, 23.0] {
                var previous = try pixels(recipe, Double(Season.all.last!.middle) + hour / 24, hour: hour)
                for season in Season.all {
                    let next = try pixels(recipe, Double(season.middle) + hour / 24, hour: hour)
                    let delta = zip(previous, next).reduce(0) { $0 + abs(Int($1.0) - Int($1.1)) }
                    // A single changed pixel or a rounding difference is not a visible transition.
                    precondition(delta > next.count, "Indistinct preview at kō \(season.number), \(landscape), \(hour)")
                    previous = next
                }
            }
            let reference = try pixels(recipe, 127)
            for key in [\Recipe.pigment, \.paper, \.wetness, \.brushwork, \.softness, \.warmth] {
                var next = recipe
                next[keyPath: key] = 1
                let adjusted = try pixels(next, 127)
                precondition(adjusted != reference)
            }
            for sky in [Sky.mist, .rain] {
                let weather = try pixels(recipe, 127, sky)
                precondition(weather != reference)
            }
        }
        print("passed 72 periods, year boundary, palette and sky controls in both scenes")
    }
}
